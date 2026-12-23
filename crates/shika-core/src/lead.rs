//! A project's Lead: the agent CLI the author talks to, which starts workers.
//!
//! A Lead outlives the app. Every project has one fixed worktree for it,
//! `<repo>/.worktrees/shika-lead`, and a saved record in `projects.json`
//! (`lead`: the CLI preset and the CLI's own conversation id). The next
//! [`Core::start_lead`] moves that worktree to the latest base when it is clean
//! and resumes the conversation when the CLI still has it. A chat Lead
//! ([`Core::start_chat_lead`]) additionally keeps final-only visible history
//! in Shika; it is never replayed.
//!
//! The Lead instructions travel in the CLI's system prompt on every start
//! (`agents::lead_flags`), so a resumed Lead reads the current text, and the
//! app does not type anything into a fresh one. Cursor has no such flag: a
//! terminal Cursor Lead gets a positional bootstrap prompt on a fresh start
//! only, and a chat one an always-applied rule while its session is created
//! (`lead_transport/cursor.rs`).
//!
//! The project's memory notes (`memory.rs`) are appended to the instructions on
//! every start, so a fresh conversation begins with what the last one learned.
//!
//! The decisions, the per-CLI facts, and the traps: `docs/lead-agent.md`.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::agents::{self, CliPreset, Conversation};
use crate::control::random_bytes;
use crate::error::{Error, Result};
use crate::memory::{self, MemoryNote};
use crate::projects::{Project, SavedLead};
use crate::pty::{PtyId, PtySink, PtySize};
use crate::session::{self, Session, WorkerEnv};
use crate::worktree::{self, JournalEntry, LeadWorktree};
use crate::{Core, PathEnv, PreparationControl};

mod commands;
mod models;
#[cfg(test)]
use commands::create_chat_within;
use commands::{check_cursor_version, create_chat};
pub use models::LeadModelChoice;

/// What a Lead is started with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadLaunch {
    /// Exported to the Lead as `SHIKA_SOCKET`.
    pub socket: PathBuf,
    /// Exported to the Lead as `SHIKA_TOKEN`.
    pub token: String,
    /// Prepended to the Lead's `PATH`; holds the `shika` command.
    pub bin_dir: PathBuf,
    /// The Lead's instructions. Passed on every start as the CLI's system
    /// prompt, so keep the text stable: it must not hold temporary paths or
    /// tokens. Refused when empty or starting with `-`, like a launch prompt.
    pub instructions: String,
    /// Cursor CLI has no system prompt flag. On a fresh Cursor start this is
    /// its one positional prompt. Ignored for every other CLI and when
    /// resuming. Validated like [`LaunchOptions::prompt`](crate::LaunchOptions).
    pub cursor_bootstrap: Option<String>,
    /// Optional model ID for a chat Lead. None leaves selection to the CLI.
    pub model: Option<String>,
}

/// Trim an optional model ID and reject malformed input before creating a Lead.
pub fn lead_model_override(text: &str) -> Result<Option<String>> {
    let model = text.trim();
    if model.is_empty() {
        return Ok(None);
    }
    if model.starts_with('-') || !valid_lead_model_id(model) {
        return Err(Error::LeadChat("Enter one model ID without spaces".into()));
    }
    Ok(Some(model.into()))
}

pub(crate) fn valid_lead_model_id(model: &str) -> bool {
    !model.is_empty() && model.len() <= 256 && model.bytes().all(|b| b.is_ascii_graphic())
}

/// Whether the Lead continued its conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeadConversation {
    /// The CLI was started on the saved conversation id.
    Resumed,
    /// A new conversation, and why.
    Fresh(FreshReason),
}

/// Why a Lead started a new conversation instead of resuming one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreshReason {
    /// Nothing was saved: a first Lead, a forgotten one, or a saved record
    /// without an id (Codex before its first message, Cursor without a chat).
    NoSavedSession,
    /// The saved id is no longer stored by its CLI.
    SessionMissing,
    /// The saved conversation belongs to another CLI than the one chosen now.
    CliChanged,
}

/// What Forget would throw away from a Lead's worktree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LeadLoss {
    /// Uncommitted changes.
    pub uncommitted: bool,
    /// Commits that are on no branch, tag, or remote-tracking ref.
    pub unreferenced_commits: bool,
}

impl LeadLoss {
    /// Whether anything would be lost.
    pub fn any(self) -> bool {
        self.uncommitted || self.unreferenced_commits
    }
}

/// A worker a Lead started whose card did not survive: its worktree is still
/// journaled but no live session owns it (the app quit). The tree is a
/// leftover the author can clean up, or a branch the Lead can look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostWorker {
    pub branch: String,
    pub path: PathBuf,
}

/// The result of [`Core::start_lead`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadStart {
    pub session: Session,
    pub conversation: LeadConversation,
    pub worktree: LeadWorktree,
    /// Workers a Lead started that have no live session, in journal order,
    /// except those an earlier restart summary already named (see
    /// [`Core::mark_workers_reported`]).
    pub lost_workers: Vec<LostWorker>,
    /// Cursor's bootstrap prompt was passed as the CLI's positional argument:
    /// a fresh Cursor start. The app counts it as the first submission; no
    /// other Lead start has a turn until the author types.
    pub bootstrap_sent: bool,
    /// Taken just before the CLI was spawned. Pass it to
    /// [`Core::discover_lead_session`].
    pub started_at: SystemTime,
}

/// What a Lead start has settled before it spawns the CLI: the session id,
/// the journaled worktree and its base, the CLI, and the conversation.
struct LeadPlan<'a> {
    id: &'a str,
    project: &'a Project,
    preset: &'a CliPreset,
    path: &'a Path,
    base_ref: &'a Option<String>,
    env: &'a PathEnv,
    instructions: &'a str,
    notes: &'a [MemoryNote],
    conversation: &'a Conversation,
    launch: &'a LeadLaunch,
    chat: bool,
}

impl Core {
    /// Starts a project's Lead in its fixed worktree
    /// (`<repo>/.worktrees/shika-lead`, detached, no branch, no preparation).
    ///
    /// - **Worktree.** Missing: created from the base New would use (fetched
    ///   first, best effort). Present, registered, clean, and with no commits
    ///   that are on no ref: moved to the latest base. Dirty, or holding such
    ///   commits: left untouched. Present but not a real directory that is a
    ///   worktree of this repository (a symbolic link included):
    ///   [`Error::LeadWorktreeInvalid`], and nothing is deleted. [`LeadStart::worktree`] says which.
    /// - **Conversation.** The project's saved Lead (`projects.json`) is
    ///   resumed when it names the same CLI, has an id, and the CLI still
    ///   stores that conversation; otherwise a new one starts and
    ///   [`LeadStart::conversation`] says why. The record is saved before this
    ///   returns, with the id Shika chose for terminal Leads (Claude Code, Pi, Cursor) or without
    ///   one (Codex; see [`Core::discover_lead_session`]).
    /// - **Arguments.** The preset's flags, the instructions (with the
    ///   project's memory notes appended, if it has any and the file reads) as
    ///   the system prompt on every start, and no positional prompt, except Cursor's
    ///   bootstrap on a fresh start. See `agents::lead_flags`.
    /// - **Environment.** `PATH` starts with `bin_dir`, plus `SHIKA_SOCKET` and
    ///   `SHIKA_TOKEN`. Every other PTY has those removed.
    ///
    /// The session has kind `Lead`, the title `Lead`, and an empty `branch`.
    /// The app must not rename, publish, diff-stat, or open shells for it; the
    /// Core methods that would refuse it with [`Error::LeadUnsupported`]. A
    /// second live Lead for a project is [`Error::LeadExists`]. A failed start
    /// removes a worktree it created and leaves an existing one alone.
    /// Blocking: runs git, may run `agent create-chat` (10 seconds at most),
    /// and spawns a process.
    pub fn start_lead(
        &self,
        project_id: &str,
        preset_id: &str,
        size: PtySize,
        sink: impl PtySink,
        launch: LeadLaunch,
    ) -> Result<LeadStart> {
        self.start_lead_inner(project_id, preset_id, size, sink, launch, false)
    }

    /// A chat Lead: the logical Lead has no PTY, and a structured child
    /// speaks the CLI's chat protocol. Same worktree, guide, conversation
    /// choice and control environment as [`Core::start_lead`]. A fresh
    /// conversation's id is preallocated by Shika (Claude Code, Pi), or
    /// reported by the handshake (Codex, Cursor CLI); either is saved by
    /// [`Core::confirm_lead_chat`] once the CLI keeps the conversation. See
    /// `Identity`. Any CLI with a chat protocol in Core starts here
    /// ([`Error::UnknownCli`] otherwise), including one the app does not offer
    /// yet: the app routes a Lead here only when
    /// [`crate::lead_chat_supported`] says so. A Cursor CLI older than the
    /// version its chat was verified with is [`Error::ChatCliTooOld`].
    /// Blocking, like `start_lead`; for Cursor it also runs `agent --version`.
    pub fn start_chat_lead(
        &self,
        project_id: &str,
        preset_id: &str,
        launch: LeadLaunch,
    ) -> Result<LeadStart> {
        crate::lead_transport::chat_cli(preset_id).ok_or(Error::UnknownCli)?;
        self.start_lead_inner(
            project_id,
            preset_id,
            PtySize::default(),
            |_, _| {},
            launch,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn start_lead_inner(
        &self,
        project_id: &str,
        preset_id: &str,
        size: PtySize,
        sink: impl PtySink,
        mut launch: LeadLaunch,
        chat: bool,
    ) -> Result<LeadStart> {
        launch.model = if chat {
            lead_model_override(launch.model.as_deref().unwrap_or_default())?
        } else {
            None
        };
        session::check_prompt(&launch.instructions)?;
        if let Some(bootstrap) = &launch.cursor_bootstrap {
            session::check_prompt(bootstrap)?;
        }
        let notes = self.memory.list(project_id).unwrap_or_default();
        let instructions = memory::instructions_with_notes(&launch.instructions, &notes);
        let env = self.path_env();
        let (preset, program) = lead_cli(env, preset_id)?;
        if self.lead_for_project(project_id).is_some() {
            return Err(Error::LeadExists);
        }
        if chat && preset.id == "cursor" {
            check_cursor_version(&program, env.path(), &preset.name)?;
        }
        let project = self.projects.get(project_id)?;
        self.freshen_base(&project);
        // A process for Cursor, so before the lock like the fetch above.
        let (conversation, how) = self.choose_conversation(&project, &preset, &program, chat);

        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        let project = self.projects.get(project_id)?;
        // Checked again under the lock: two starts cannot both pass.
        if self.lead_for_project(project_id).is_some() {
            return Err(Error::LeadExists);
        }
        let git = self.git()?;
        let id = session::new_id(&self.taken_ids()?);
        let base = worktree::resolve_base(
            &git,
            env.path(),
            &project.path,
            project.base_branch.as_deref(),
        )?;
        let started_at = SystemTime::now();
        // The rule a chat Cursor Lead's session is created with must never
        // show in `git status`, or a leftover would keep the tree from moving
        // and make Forget ask about changes.
        if chat && preset.id == "cursor" {
            let rule = format!("/{}", crate::lead_transport::CURSOR_RULE);
            worktree::ensure_excluded_path(&git, env.path(), &project.path, &rule)?;
        }
        let tree = worktree::prepare_lead_worktree(&git, env.path(), &project.path, base.start())?;
        let created = tree == LeadWorktree::Created;
        let path = worktree::lead_worktree_path(&project.path);
        if let Err(err) = self.claim_lead_journal_entry(&project, &path, &base.reference) {
            if created {
                let _ = worktree::remove_worktree(&git, env.path(), &project.path, &path, true);
            }
            return Err(err);
        }
        // Keeps leftovers from offering the tree while the launch completes.
        self.preparing
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                path.clone(),
                (project.id.clone(), PreparationControl::default()),
            );
        let plan = LeadPlan {
            id: &id,
            project: &project,
            preset: &preset,
            path: &path,
            base_ref: &base.reference,
            env,
            instructions: &instructions,
            notes: &notes,
            conversation: &conversation,
            launch: &launch,
            chat,
        };
        let launched = self.launch_lead(&plan, program, size, sink);
        self.preparing
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&path);
        let (session, bootstrap_sent) = match launched {
            Ok(launched) => launched,
            Err(err) => {
                // Nothing ran in a tree made for this start, so it is safe to
                // remove outright. An older tree may hold the author's work.
                if created
                    && worktree::remove_worktree(&git, env.path(), &project.path, &path, true)
                        .is_ok()
                {
                    self.journal.remove_path(&path)?;
                }
                return Err(err);
            }
        };
        let lost_workers = self.unreported_lost_workers(&project.id);
        Ok(LeadStart {
            session,
            conversation: how,
            worktree: tree,
            lost_workers,
            bootstrap_sent,
            started_at,
        })
    }

    /// An entry left by an earlier incarnation of this project (removed and
    /// added again) is claimed by the current one, or Leftovers would offer
    /// the tree. A missing entry is added.
    fn claim_lead_journal_entry(
        &self,
        project: &Project,
        path: &Path,
        base_ref: &Option<String>,
    ) -> Result<()> {
        let journaled = self.journal.list().map(|entries| {
            entries
                .iter()
                .find(|entry| entry.path == path)
                .map(|entry| entry.project_id.clone())
        });
        match journaled {
            Ok(Some(owner)) if owner == project.id => Ok(()),
            Ok(Some(_)) => self.journal.set_project(path, &project.id),
            Ok(None) => self.journal.add(&JournalEntry {
                project_id: project.id.clone(),
                branch: String::new(),
                path: path.to_path_buf(),
                base_ref: base_ref.clone(),
                started_by_lead: false,
                recovery: None,
            }),
            Err(err) => Err(err),
        }
    }

    /// Spawns the Lead's CLI, or its chat transport for a chat Lead,
    /// saves its record, and registers the session. Returns the session and
    /// whether Cursor's bootstrap prompt was passed. A failed save stops what
    /// was spawned.
    fn launch_lead(
        &self,
        plan: &LeadPlan,
        program: PathBuf,
        size: PtySize,
        sink: impl PtySink,
    ) -> Result<(Session, bool)> {
        let control = WorkerEnv {
            socket: plan.launch.socket.clone(),
            token: plan.launch.token.clone(),
            bin_dir: plan.launch.bin_dir.clone(),
        };
        let args = agents::lead_flags(plan.preset, plan.path, plan.instructions, plan.conversation);
        // A chat Cursor Lead gets its instructions as a rule instead.
        let bootstrap = match plan.conversation {
            Conversation::Fresh { .. } if plan.preset.id == "cursor" && !plan.chat => {
                plan.launch.cursor_bootstrap.as_deref()
            }
            _ => None,
        };
        let bootstrap_sent = bootstrap.is_some();
        let chat_transport = if plan.chat {
            Some(self.start_lead_chat(plan, &program, &control)?)
        } else {
            None
        };
        let started = std::time::SystemTime::now();
        let (pty, activity) = if plan.chat {
            (None, None)
        } else {
            let (pty, activity) = self.open_agent(
                plan.preset,
                program,
                plan.path,
                size,
                Some(&control),
                true,
                args,
                bootstrap,
                sink,
            )?;
            (Some(pty), activity)
        };
        let saved = saved_lead(plan, chat_transport.as_ref());
        if let Err(err) = self.projects.set_lead(&plan.project.id, Some(saved)) {
            if let Some(pty) = pty {
                self.ptys.close(pty);
            }
            if let Some(activity) = &activity {
                activity.cleanup();
            }
            return Err(err);
        }
        let session = lead_session(plan, pty, started);
        if let Some(activity) = activity {
            self.sessions.remember_activity(&session.id, activity);
        }
        if let Some(transport) = chat_transport {
            self.chats
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(plan.id.to_string(), std::sync::Arc::new(transport));
        }
        self.sessions.insert(session.clone());
        Ok((session, bootstrap_sent))
    }

    /// Starts the chat transport on the chosen conversation, with the same
    /// control environment a terminal Lead gets. A fresh conversation's id is
    /// the one Shika chose, or empty here when the handshake reports it.
    fn start_lead_chat(
        &self,
        plan: &LeadPlan,
        program: &Path,
        control: &WorkerEnv,
    ) -> Result<crate::lead_transport::ChatTransport> {
        let cli = crate::lead_transport::chat_cli(&plan.preset.id).ok_or(Error::UnknownCli)?;
        let conversation_id = match plan.conversation {
            Conversation::Fresh { id: Some(id) } | Conversation::Resume { id } => id.clone(),
            Conversation::Fresh { id: None } if identity(cli, true) == Some(Identity::Reported) => {
                String::new()
            }
            // A preallocation or creation that failed.
            Conversation::Fresh { id: None } => return Err(Error::UnknownCli),
        };
        let usage = self.cli_home.as_ref().zip(self.usage.get());
        crate::lead_transport::ChatTransport::start(crate::lead_transport::ChatLaunch {
            cli,
            // Codex indexes app-server threads as `vscode`, which the cwd
            // source never finds: register the thread once its id is known.
            usage: usage
                .filter(|_| cli != "codex")
                .and_then(|(home, usage)| usage.register(home, cli, plan.path)),
            usage_threads: usage
                .filter(|_| cli == "codex")
                .map(|(home, usage)| usage.codex_threads(home, plan.path)),
            program: program.to_path_buf(),
            cwd: plan.path.to_path_buf(),
            path: session::control_path(&control.bin_dir, plan.env.path()),
            env: session::control_env(&control.socket, &control.token),
            instructions: plan.instructions.to_string(),
            model: plan.launch.model.clone(),
            notes: plan.notes.iter().map(|note| note.text.clone()).collect(),
            conversation: conversation_id,
            resumed: matches!(plan.conversation, Conversation::Resume { .. }),
            instructed: false,
            history: plan
                .project
                .lead
                .as_ref()
                .and_then(|saved| saved.chat_history.clone()),
            data: self.data_dir.clone(),
            project: plan.project.id.clone(),
        })
        .map_err(Error::LeadChat)
    }

    /// Workers a Lead started that have no live session, except those an
    /// earlier restart summary already named.
    fn unreported_lost_workers(&self, project_id: &str) -> Vec<LostWorker> {
        let reported = self
            .projects
            .get(project_id)
            .ok()
            .and_then(|project| project.lead)
            .map(|lead| lead.reported_workers)
            .unwrap_or_default();
        self.lost_workers(project_id)
            .unwrap_or_default()
            .into_iter()
            .filter(|worker| !reported.contains(&worker.path))
            .collect()
    }

    /// The project's live Lead, if any. Quick.
    pub fn lead_for_project(&self, project_id: &str) -> Option<Session> {
        self.sessions
            .all()
            .into_iter()
            .find(|session| session.is_lead() && session.project_id == project_id)
    }

    /// The live workers a Lead started, in creation order. Quick.
    pub fn workers_of(&self, lead_id: &str) -> Vec<Session> {
        self.sessions
            .all()
            .into_iter()
            .filter(|session| session.started_by.as_deref() == Some(lead_id))
            .collect()
    }

    /// Stops a live Lead and keeps everything else: its fixed worktree, the
    /// journal entry, and the saved record, so the next [`Core::start_lead`]
    /// resumes it. The worktree is not checked; the Lead never codes, and a
    /// dirty tree is reported by the next start. Its workers stay live.
    /// [`Error::UnknownSession`] for an id that is not a live Lead. Blocking:
    /// waits for the operations lock.
    pub fn stop_lead(&self, lead_id: &str) -> Result<()> {
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        let lead = self
            .sessions
            .get(lead_id)
            .filter(|session| session.is_lead())
            .ok_or(Error::UnknownSession)?;
        self.hang_up(&lead);
        self.sessions.remove(lead_id);
        Ok(())
    }

    /// The project's Lead memory notes in order. A missing file is no notes;
    /// one that does not parse is [`Error::MemoryUnreadable`]. Quick.
    pub fn lead_memory(&self, project_id: &str) -> Result<Vec<MemoryNote>> {
        self.memory.list(project_id)
    }

    /// Appends a note and returns its 1-based number. [`Error::MemoryRefused`]
    /// for an empty or long note or a full memory,
    /// [`Error::MemoryUnreadable`] for a corrupt file, which is left as it is.
    /// Quick.
    pub fn remember(&self, project_id: &str, text: &str) -> Result<usize> {
        self.projects.get(project_id)?;
        self.memory.add(project_id, text)
    }

    /// Removes note `number` (1-based); later notes move up.
    /// [`Error::MemoryRefused`] for a number there is no note for. Quick.
    pub fn forget_note(&self, project_id: &str, number: usize) -> Result<()> {
        self.memory.remove(project_id, number)
    }

    /// Where the project's memory file is (it may not exist yet). Quick.
    pub fn memory_path(&self, project_id: &str) -> Result<PathBuf> {
        self.memory.path(project_id)
    }

    /// The project's saved Lead record, if any. Quick.
    pub fn saved_lead(&self, project_id: &str) -> Result<Option<SavedLead>> {
        Ok(self.projects.get(project_id)?.lead)
    }

    /// Sets or clears the saved Lead's conversation id. [`Error::NoSavedLead`]
    /// without a saved Lead. Blocking: waits for the operations lock so it
    /// cannot race the commit of an in-flight conversation discovery.
    pub fn set_lead_session(&self, project_id: &str, session_id: Option<&str>) -> Result<()> {
        if let Some(id) = session_id
            && !agents::valid_conversation_id(id)
        {
            return Err(Error::InvalidPrompt(
                "That conversation id is not valid.".into(),
            ));
        }
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        self.projects
            .set_lead_session(project_id, session_id.map(str::to_string))
    }

    /// Finds the conversation id of the live Lead `lead_id` whose CLI chooses
    /// its own (Codex) and saves it. Returns `None` for a stopped or replaced
    /// Lead, the saved id at once if there is one, `None` for
    /// a CLI whose id Shika chose or cannot find, and `None` until Codex has
    /// written the conversation: Codex creates it when the first message is
    /// submitted, not at launch, so poll this (every few seconds, off the UI
    /// thread) until it returns an id or the Lead closes. `since` is
    /// [`LeadStart::started_at`]: only a conversation in the Lead's worktree
    /// that began at or after it counts, and the newest wins. Blocking:
    /// reads Codex's database.
    pub fn discover_lead_session(
        &self,
        lead_id: &str,
        since: SystemTime,
    ) -> Result<Option<String>> {
        let Some(lead) = self
            .sessions
            .get(lead_id)
            .filter(|session| session.is_lead())
        else {
            return Ok(None);
        };
        let project = self.projects.get(&lead.project_id)?;
        let saved = project.lead.ok_or(Error::NoSavedLead)?;
        // A chat Lead's id comes from its handshake (`confirm_lead_chat`).
        let chat = self
            .chats
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains_key(lead_id);
        if saved.session_id.is_some() || chat {
            return Ok(saved.session_id);
        }
        let Some(home) = self.cli_home.as_ref().filter(|_| saved.cli == "codex") else {
            return Ok(None);
        };
        let since_ms = since
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as i64);
        let worktree = worktree::lead_worktree_path(&project.path);
        let Some(id) = home
            .codex_session_since(&worktree, since_ms)
            .filter(|id| agents::valid_conversation_id(id))
        else {
            return Ok(None);
        };
        self.save_discovered_lead_session(&lead, id)
    }

    /// Commit a lookup only while its exact live Lead still owns the saved
    /// record. Never hold the operations lock across the provider read:
    /// SQLite may be busy while the author stops or replaces the Lead.
    pub(super) fn save_discovered_lead_session(
        &self,
        lead: &Session,
        id: String,
    ) -> Result<Option<String>> {
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        if self.sessions.get(&lead.id).as_ref() != Some(lead) {
            return Ok(None);
        }
        let Some(saved) = self.projects.get(&lead.project_id)?.lead else {
            return Ok(None);
        };
        if saved.cli != lead.preset_id {
            return Ok(None);
        }
        if let Some(id) = saved.session_id {
            return Ok(Some(id));
        }
        self.projects
            .set_lead_session(&lead.project_id, Some(id.clone()))?;
        Ok(Some(id))
    }

    /// Forgets the project's Lead: removes its fixed worktree and journal
    /// entry, then the saved record. The next Lead starts a new conversation.
    /// [`Error::LeadRunning`] while it is live (close it first). A tree with
    /// uncommitted changes or commits that are on no ref is
    /// [`Error::WorktreeHasChanges`] unless `discard` says the author agreed to
    /// lose them. Anything at the fixed path that is not a real directory
    /// registered as a worktree of this repository (a symbolic link, a plain
    /// folder, another repository's tree) is never touched; the record and
    /// journal entry still go. Blocking: runs git.
    pub fn forget_lead(&self, project_id: &str, discard: bool) -> Result<()> {
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        if self.lead_for_project(project_id).is_some() {
            return Err(Error::LeadRunning);
        }
        let project = self.projects.get(project_id)?;
        let git = self.git()?;
        let env = self.path_env().path();
        let path = worktree::lead_worktree_path(&project.path);
        if lead_tree_present(&git, env, &project.path, &path)? {
            if !discard && lead_tree_loss(&git, env, &path)?.any() {
                return Err(Error::WorktreeHasChanges(None));
            }
            worktree::remove_worktree(&git, env, &project.path, &path, discard)?;
        }
        self.journal.remove_path(&path)?;
        crate::lead_chat_store::delete(&self.data_dir, project_id).map_err(Error::LeadChat)?;
        self.projects.set_lead(project_id, None)
    }

    /// Workers a Lead started in this project whose worktree is journaled but
    /// has no live session, in journal order. Quick.
    pub fn lost_workers(&self, project_id: &str) -> Result<Vec<LostWorker>> {
        let live = self.sessions.all();
        let preparing = self.preparing.lock().unwrap_or_else(|e| e.into_inner());
        Ok(self
            .journal
            .list()?
            .into_iter()
            .filter(|entry| {
                entry.project_id == project_id
                    && entry.started_by_lead
                    && !live.iter().any(|session| session.worktree == entry.path)
                    && !preparing.contains_key(&entry.path)
            })
            .map(|entry| LostWorker {
                branch: entry.branch,
                path: entry.path,
            })
            .collect())
    }

    /// Records that the restart summary named these workers, so the next
    /// start does not repeat them. Entries whose worktree is gone are dropped.
    /// [`Error::NoSavedLead`] without a saved Lead. Quick.
    pub fn mark_workers_reported(&self, project_id: &str, paths: &[PathBuf]) -> Result<()> {
        self.projects.mark_workers_reported(project_id, paths)
    }

    /// Whether Forget would discard anything from the project's fixed Lead
    /// worktree: see [`Core::lead_loss`]. False when there is no tree.
    /// Blocking: runs git.
    pub fn lead_has_changes(&self, project_id: &str) -> Result<bool> {
        Ok(self.lead_loss(project_id)?.any())
    }

    /// What Forget would discard from the project's fixed Lead worktree:
    /// uncommitted changes and commits on no ref. Nothing when there is no
    /// tree, or when the fixed path is not a real directory registered as a
    /// worktree of this repository (such a path is never touched).
    /// Blocking: runs git.
    pub fn lead_loss(&self, project_id: &str) -> Result<LeadLoss> {
        let project = self.projects.get(project_id)?;
        let path = worktree::lead_worktree_path(&project.path);
        let git = self.git()?;
        let env = self.path_env().path();
        if !lead_tree_present(&git, env, &project.path, &path)? {
            return Ok(LeadLoss::default());
        }
        lead_tree_loss(&git, env, &path)
    }

    /// Whether the CLI still stores the saved Lead's conversation: `Some`
    /// when Shika can tell (Claude Code, Codex, Pi, and a chat Lead whose CLI
    /// said it has no such conversation, as Cursor CLI's `session/load`
    /// does), `None` for a CLI it cannot read (Cursor), without a saved
    /// conversation id, or without a home directory. [`Error::NoSavedLead`]
    /// without a saved Lead. Blocking: reads the CLI's files.
    pub fn saved_lead_session_exists(&self, project_id: &str) -> Result<Option<bool>> {
        let project = self.projects.get(project_id)?;
        let saved = project.lead.ok_or(Error::NoSavedLead)?;
        let Some(id) = saved
            .session_id
            .as_deref()
            .filter(|id| agents::valid_conversation_id(id))
        else {
            return Ok(None);
        };
        // The live chat Lead's transport resumed exactly the saved id.
        if let Some(lead) = self.lead_for_project(project_id)
            && lead.preset_id == saved.cli
            && self
                .chats
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&lead.id)
                .is_some_and(|chat| chat.conversation_missing())
        {
            return Ok(Some(false));
        }
        let cwd = worktree::lead_worktree_path(&project.path);
        Ok(self
            .cli_home
            .as_ref()
            .and_then(|home| home.session_exists(&saved.cli, id, &cwd)))
    }

    /// Whether this journal entry is the fixed worktree of a project that
    /// still has a saved Lead. Leftovers never offers it: Forget does.
    pub(crate) fn is_saved_lead_worktree(&self, entry: &JournalEntry) -> bool {
        entry.branch.is_empty()
            && self.projects.list().is_ok_and(|projects| {
                projects.iter().any(|project| {
                    project.id == entry.project_id
                        && project.lead.is_some()
                        && worktree::lead_worktree_path(&project.path) == entry.path
                })
            })
    }

    /// Picks the conversation this start uses and why. Called before the
    /// operations lock: Cursor's new chat is a process.
    fn choose_conversation(
        &self,
        project: &Project,
        preset: &CliPreset,
        program: &Path,
        chat: bool,
    ) -> (Conversation, LeadConversation) {
        let fresh = |reason| {
            (
                Conversation::Fresh {
                    id: self.new_conversation_id(preset, chat, program, &project.path),
                },
                LeadConversation::Fresh(reason),
            )
        };
        let Some(saved) = &project.lead else {
            return fresh(FreshReason::NoSavedSession);
        };
        if saved.cli != preset.id {
            return fresh(FreshReason::CliChanged);
        }
        let Some(id) = saved
            .session_id
            .as_deref()
            .filter(|id| agents::valid_conversation_id(id))
        else {
            return fresh(FreshReason::NoSavedSession);
        };
        // A CLI that keeps nothing Shika can read (Cursor), or no home
        // directory, is assumed to still have it.
        let cwd = worktree::lead_worktree_path(&project.path);
        let exists = self
            .cli_home
            .as_ref()
            .and_then(|home| home.session_exists(&preset.id, id, &cwd))
            .unwrap_or(true);
        if exists {
            (
                Conversation::Resume { id: id.to_string() },
                LeadConversation::Resumed,
            )
        } else {
            fresh(FreshReason::SessionMissing)
        }
    }

    /// The id a fresh conversation is started with, by its [`Identity`]:
    /// one Shika generates, one from `agent create-chat`, or none when the
    /// CLI reports it after the launch.
    fn new_conversation_id(
        &self,
        preset: &CliPreset,
        chat: bool,
        program: &Path,
        repo: &Path,
    ) -> Option<String> {
        match identity(&preset.id, chat)? {
            Identity::Preallocated => Some(new_uuid()),
            Identity::Created => create_chat(program, self.path_env().path(), repo),
            Identity::Reported => None,
        }
    }
}

/// Where a fresh Lead conversation's id comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Identity {
    /// Shika generates it and passes it at launch (Claude Code, Pi).
    Preallocated,
    /// The CLI reports it once running: a chat handshake (Codex
    /// `thread/start`), or a terminal Codex's index after its first message
    /// ([`Core::discover_lead_session`]).
    Reported,
    /// A CLI command creates it before the launch (Cursor's
    /// `agent create-chat`).
    Created,
}

/// How a fresh Lead on `preset` gets its id, as a chat Lead (`chat`, which
/// needs a chat protocol, `lead_transport::chat_cli`) or a terminal one. A
/// chat Cursor Lead's id comes from `session/new`: an id `agent create-chat`
/// makes is a terminal chat, which ACP cannot load.
pub(crate) fn identity(preset: &str, chat: bool) -> Option<Identity> {
    match (preset, chat) {
        ("claude" | "pi", _) => Some(Identity::Preallocated),
        ("codex", _) | ("cursor", true) => Some(Identity::Reported),
        ("cursor", false) => Some(Identity::Created),
        _ => None,
    }
}

/// Whether the fixed Lead path is the Lead's worktree: a real directory (not a
/// symbolic link), registered in the repository, with valid Git discovery
/// and matching repository identity. Anything else is never read or removed.
fn lead_tree_present(git: &Path, path_env: &str, repo: &Path, path: &Path) -> Result<bool> {
    worktree::is_verified_worktree(git, path_env, repo, path)
}

fn lead_tree_loss(git: &Path, path_env: &str, path: &Path) -> Result<LeadLoss> {
    Ok(LeadLoss {
        uncommitted: worktree::is_dirty(git, path_env, path)?,
        unreferenced_commits: worktree::has_unreferenced_commits(git, path_env, path)?,
    })
}

/// A random (version 4) UUID in lowercase hex, as Claude Code's `--session-id`
/// requires. Failing to read randomness panics, like [`crate::control::new_token`].
fn new_uuid() -> String {
    let mut bytes = random_bytes::<16>().expect("could not read /dev/urandom");
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// The chosen CLI preset and its binary on the login-shell PATH.
fn lead_cli(env: &PathEnv, preset_id: &str) -> Result<(CliPreset, PathBuf)> {
    let preset = agents::presets_from(env)
        .into_iter()
        .find(|preset| preset.id == preset_id)
        .ok_or(Error::UnknownCli)?;
    let program = preset
        .path
        .clone()
        .ok_or_else(|| Error::CliNotFound(preset.name.clone()))?;
    Ok((preset, program))
}

/// The record `projects.json` keeps for a Lead just started: its CLI, the
/// conversation id to resume (none yet for a fresh chat Lead), the chat
/// history identity, and reported workers whose folders still exist.
fn saved_lead(
    plan: &LeadPlan,
    chat_transport: Option<&crate::lead_transport::ChatTransport>,
) -> SavedLead {
    SavedLead {
        cli: plan.preset.id.clone(),
        model: plan.launch.model.clone(),
        session_id: match plan.conversation {
            Conversation::Fresh { id } => {
                if plan.chat {
                    None
                } else {
                    id.clone()
                }
            }
            Conversation::Resume { id } => Some(id.clone()),
        },
        chat_history: chat_transport
            .map(|transport| transport.history.clone())
            .or_else(|| {
                plan.project
                    .lead
                    .as_ref()
                    .and_then(|saved| saved.chat_history.clone())
            }),
        reported_workers: plan
            .project
            .lead
            .as_ref()
            .map(|lead| {
                let mut kept = lead.reported_workers.clone();
                kept.retain(|path| path.exists());
                kept
            })
            .unwrap_or_default(),
    }
}

/// The live session for a Lead: kind `Lead`, title `Lead`, no branch.
fn lead_session(plan: &LeadPlan, pty: Option<PtyId>, started: SystemTime) -> Session {
    Session {
        id: plan.id.to_string(),
        project_id: plan.project.id.clone(),
        preset_id: plan.preset.id.clone(),
        preset_name: plan.preset.name.clone(),
        title: "Lead".into(),
        manual_title: false,
        branch: String::new(),
        repo: plan.project.path.clone(),
        worktree: plan.path.to_path_buf(),
        base_ref: plan.base_ref.clone(),
        pty,
        shell_ptys: Vec::new(),
        cli_titled: false,
        prompt_named: false,
        agent_started: started,
        kind: crate::SessionKind::Lead,
        started_by: None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn model_override_is_optional_and_is_one_argument() {
        use super::lead_model_override;
        assert_eq!(lead_model_override(" \t").unwrap(), None);
        assert_eq!(
            lead_model_override("  provider/model[fast=false]  ")
                .unwrap()
                .as_deref(),
            Some("provider/model[fast=false]")
        );
        for bad in ["--help", "two IDs", "model\nmodel", "id\x1b[K"] {
            assert!(lead_model_override(bad).is_err(), "{bad:?}");
        }
        assert!(lead_model_override(&"x".repeat(257)).is_err());
    }

    use super::*;
    use crate::lead_transport::chat_cli;
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    #[test]
    fn only_accepted_chat_clis_are_shipped_and_each_has_a_protocol() {
        // Codex, Pi and Cursor CLI passed their acceptance on 2026-11-20.
        for cli in ["claude", "codex", "pi", "cursor"] {
            assert!(crate::lead_chat_supported(cli), "{cli}");
        }
        for cli in ["antigravity", "terminal", "kiro", ""] {
            assert!(!crate::lead_chat_supported(cli), "{cli}");
        }
        for cli in crate::control::CLI_IDS {
            assert!(!crate::lead_chat_supported(cli) || chat_cli(cli).is_some());
        }
    }

    #[test]
    fn every_chat_protocol_has_an_identity_source() {
        for cli in crate::control::CLI_IDS {
            assert_eq!(
                chat_cli(cli).is_some(),
                identity(cli, true).is_some(),
                "{cli}"
            );
            // Antigravity CLI runs tasks only, so it has no Lead id at all.
            assert_eq!(
                identity(cli, false).is_some(),
                cli != "antigravity",
                "{cli}"
            );
        }
        assert_eq!(identity("claude", true), Some(Identity::Preallocated));
        assert_eq!(identity("codex", true), Some(Identity::Reported));
        assert_eq!(identity("pi", true), Some(Identity::Preallocated));
        assert_eq!(identity("pi", false), Some(Identity::Preallocated));
        assert_eq!(identity("cursor", false), Some(Identity::Created));
        assert_eq!(identity("cursor", true), Some(Identity::Reported));
        assert_eq!(identity("codex", false), Some(Identity::Reported));
        assert_eq!(identity("kiro", false), None);
    }

    /// A directory reserved with `create_dir`, never adopted, removed on drop.
    struct Dir(PathBuf);

    impl Dir {
        fn new() -> Self {
            loop {
                let path = std::env::temp_dir().join(format!(
                    "shika-lead-test-{}-{}",
                    std::process::id(),
                    crate::control::new_token()
                ));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(err) => panic!("could not reserve a directory: {err}"),
                }
            }
        }

        fn script(&self, body: &str) -> PathBuf {
            let path = self.0.join("agent");
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn uuids_are_version_4_and_differ() {
        let (a, b) = (new_uuid(), new_uuid());
        assert_ne!(a, b);
        let parts: Vec<_> = a.split('-').map(str::len).collect();
        assert_eq!(parts, [8, 4, 4, 4, 12]);
        assert!(a.chars().all(|c| c == '-' || c.is_ascii_hexdigit()));
        assert!(!a.chars().any(|c| c.is_ascii_uppercase()));
        assert_eq!(a.as_bytes()[14], b'4', "{a}");
        assert!(matches!(a.as_bytes()[19], b'8' | b'9' | b'a' | b'b'), "{a}");
        assert!(agents::valid_conversation_id(&a));
    }

    #[test]
    fn create_chat_reads_one_id_given_the_login_path_and_the_repo_as_cwd() {
        let dir = Dir::new();
        let cwd = dir.0.canonicalize().unwrap();
        // Prints an id only when it got the subcommand, the PATH it was
        // handed, and the directory it was asked to run in.
        let program = dir.script(&format!(
            "[ \"$1\" = create-chat ] && [ \"$PATH\" = /login/path ] \
             && [ \"$(pwd -P)\" = '{}' ] && echo '  5c0ffee0-0000-4000-8000-000000000001  '",
            cwd.display()
        ));
        assert_eq!(
            create_chat_within(&program, "/login/path", &cwd, Duration::from_secs(5)).as_deref(),
            Some("5c0ffee0-0000-4000-8000-000000000001")
        );
        assert_eq!(
            create_chat_within(&program, "/other/path", &cwd, Duration::from_secs(5)),
            None
        );
    }

    #[test]
    fn create_chat_gives_up_on_failure_garbage_and_silence() {
        let cwd = std::env::temp_dir();
        let wait = Duration::from_secs(5);
        for (body, why) in [
            ("exit 1", "failure"),
            ("echo 5c0ffee0; exit 1", "failure with output"),
            ("exit 0", "no output"),
            ("echo --resume", "a flag"),
            ("echo 'two words'", "garbage"),
        ] {
            let dir = Dir::new();
            assert_eq!(
                create_chat_within(&dir.script(body), "", &cwd, wait),
                None,
                "{why}"
            );
        }
        assert_eq!(
            create_chat_within(Path::new("/no/such/agent"), "", &cwd, wait),
            None
        );
        let dir = Dir::new();
        let started = Instant::now();
        assert_eq!(
            create_chat_within(
                &dir.script("sleep 30"),
                "",
                &cwd,
                Duration::from_millis(200)
            ),
            None
        );
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
