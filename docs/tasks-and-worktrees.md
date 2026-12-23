# Tasks and worktrees

The core lifecycle every other feature builds on: a project, a fresh worktree per task, the git checks Close relies on, and leftovers after quit. Read this before changing worktree creation, checkout sessions, the base branch, the dirty or unpushed checks, Close, or leftovers.

Related guides: [branch-naming.md](branch-naming.md) for how the draft branch gets its name, [branch-switch-close.md](branch-switch-close.md) for Close after the user switched branches, [worktree-preparation.md](worktree-preparation.md) for optional setup before the CLI starts, [publishing.md](publishing.md) for Create PR, and [terminal-tabs.md](terminal-tabs.md) for PTY ownership. [MANUAL_CHECKS.md](../MANUAL_CHECKS.md) records acceptance evidence.

## Projects

- A project is a local git repository. A nested folder becomes the repository root (`git rev-parse --show-toplevel`), and Shika says so.
- Projects persist in `projects.json` as `{ id, name, path, baseBranch?, approvedPreparation?, worktreeSetupReviewed? }`. The last two fields separate local setup consent from the onboarding preference; see [preparation state](worktree-preparation.md#configuration-consent-and-onboarding-state). The name is the folder name.
- Live sessions do not persist or auto-launch. Relaunch shows projects and offers leftover worktrees. A small journal hint allows explicit recovery below; terminal buffers, status, tabs, and PTY ids remain memory only.

## A new task

New also offers [Terminal](terminal-tasks.md): the same fresh worktree and approved preparation, then a pinned login shell instead of an agent. Generated names stay until explicit naming or an agent is started; shell commands never name branches. Reopen can start a fresh Terminal in an existing verified worktree without an installed agent.

Cmd+N opens New agent with **Create worktree** on. Leaving it on creates one fresh worktree per task. Switching it off explicitly starts a [checkout session](#checkout), one per project, which owns no git state. New never reuses an old worktree, because reuse is how stale files leak into the next task. Explicit Reopen continues an existing task instead of creating a new one. Tasks in one repository are independent; Shika does not resolve conflicts between agents.

Before allocation, author New may offer [first-use setup review](worktree-preparation.md#first-new) or approval of an existing config. Cancelling allocates nothing. This does not change the fresh-worktree lifecycle below.

1. Append `.worktrees/` to `$(git rev-parse --git-path info/exclude)` if the line is missing. Never edit the user's `.gitignore`.
2. Create the draft from the main repository:

   ```sh
   git worktree add --no-track -b shika-draft-<id> <repo>/.worktrees/shika-draft-<id> <start>
   ```

   `--no-track` is required. Starting from `origin/dev` would otherwise make `origin/dev` the upstream, so a fresh card would look pushed and a plain `git push` would target `dev`.
3. Journal ownership before optional approved [copy/setup](worktree-preparation.md#launch-lifecycle-and-lock-boundaries). If preparation is configured, it must finish successfully before the CLI starts; without configuration, no setup is inferred.
4. Refresh the new index once, outside the operations lock, before that copy/setup and the CLI:

   ```sh
   git -C <worktree> update-index -q --refresh --force-write-index
   ```

   A checkout stamps most files in the second it writes the index, and git re-reads every file stamped in the index's own second or later ("racily clean") on each status and diff. The diff stat and Changes read with `GIT_OPTIONAL_LOCKS=0`, so they never rewrite the index themselves. If the refresh lands in the checkout's second and the index has at least 10,000 entries, Shika waits that second out and refreshes once more; a smaller index skips the wait, because its racy reads cost less than up to a second on every New. Measured 2026-11-19 on a synthetic 50,000-file repo: a racy diff read took 0.13 to 0.34s, a refreshed one 0.09s, and the refresh with its wait about 0.85s. The refresh is best effort: a failure never fails the task. `--force-write-index` covers older git (such as 2.30), which skips the write when racy entries check out clean.
5. Start the CLI in that folder, with the New picker's optional prompt as its last argument (empty passes none; see [keyboard-flow.md](keyboard-flow.md#the-new-prompt)), the login-shell `PATH`, `PWD` set to the worktree, and `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_COMMON_DIR`, and `GIT_OBJECT_DIRECTORY` removed. The launch arguments are in [AGENTS.md](../AGENTS.md#clis-and-launch-arguments).

Shika creates the worktree. Never pass a CLI's own worktree flag, such as Cursor's or Codex's `--worktree`.

### First-run folder trust

A fresh worktree is a folder the CLI has never seen, so some CLIs stop on a trust dialog before the prompt is read. Checked in a real pseudo-terminal (50x160, terminal queries answered) on 2026-10-09, in a new repository with a `git worktree add` worktree, never typing a prompt:

| CLI | Version | With Shika's args | Session-local option |
| --- | --- | --- | --- |
| Codex | 0.161.0 | "Folder access ... Trust this folder?" (trust would apply to the repository root) | `-c 'projects={"<worktree>"={trust_level="trusted"}}'`: the dialog does not appear, with a plain path, and with spaces, dots, quotes and backslashes in the path. |
| Cursor CLI | 2026.10.01 | none | `--trust` is already passed |
| Pi | 1.1.0 | none (a fresh repository has no project resources to approve) | `--approve` is already passed |
| Antigravity CLI | 1.6.3 | "Do you trust the contents of this project?" (checked 2026-12-23) | `--settings '{"trustedWorkspaces":["<worktree>"]}'`: the dialog does not appear. |
| Claude Code | 2.1.296 | "Is this a project you created or one you trust?" in a repository never trusted in Claude Code; none once the repository is trusted (see below) | none. `--help` documents no interactive trust flag; only `-p` skips it. Shika passes nothing. |

Claude Code notes. Claude Code stores folder trust under the main repository's path, even inside a linked worktree: it follows the worktree's `.git` file back to the main checkout. Checked 2026-11-19 with Claude Code 2.1.311: a detached worktree of a repository already trusted in Claude Code, placed outside that repository, went straight to the prompt with no trust dialog. So the dialog above, from the 2026-10-09 run in a brand-new repository, appears only while the repository itself has never been trusted, probably once per repository (not verified). Where the worktree lives does not affect it.

Codex notes. The override is a per-process config layer, so `~/.codex/config.toml` is never written (checked before and after every run). The dotted form `-c 'projects."<path>".trust_level="trusted"'` is silently ignored by 0.161.0; the inline table is required. Trusting the worktree path alone is enough, so the repository root is not trusted. The path is resolved with `canonicalize` first because Codex compares it with its working directory, and it is escaped as a TOML basic string. The arguments are built by `agents::launch_flags` for every Codex launch: author tasks, checkout sessions, Lead workers, and the Lead. For a checkout session the override names the repository root instead of a worktree. The prompt stays the last argument. Recheck the dialog and `--help` before changing this, because the `-c` key shape is not a documented contract.

Antigravity CLI notes. `--settings` layers over `~/.gemini/antigravity-cli/settings.json` for one session and is never saved, so the author's model and other settings still apply and the file does not change. Trusting the repository root does not cover a worktree inside it. `agy` compares the working directory as `PWD` spells it, so a path through a symlink is listed in both forms; with only the resolved path the dialog still appears. Answering the dialog by hand does save the path. `agents::launch_flags` adds the flag to every launch, and `--conversation <id>` resumes. An id `agy` does not have starts a new conversation silently, so Reopen offers resume only when both its summary row and its stored file exist.

The folder keeps its `shika-draft-<id>` name for the life of the task, because the agent is already running inside it. Only the branch is renamed.

## Checkout

Decided 2026-10-26: Shika stays worktree-first. A checkout session is a quiet utility for questions about the repository folder the author added, on whatever branch it currently has checked out. It is documented, not advertised as a feature on the landing page or in README bullets. Call it "checkout", not "main" or "primary"; the author's branch may be `dev`.

### Start and display

- **Cmd+Shift+N** or **Agent > New Agent in Checkout** opens **New agent** with the footer's **Create worktree** switch off. Ordinary Cmd+N and `+` open the same picker with it on. Click the label/track or press Space to change location without starting anything. Settings > Keyboard can rebind the checkout chord. Entry is inert while busy or under an overlay.
- Targeting follows Cmd+N: clicked project header, else selected card's project, else first project; with no projects, Add project opens. Tab changes projects, keeping the switch state. Off shows "Runs in your project folder on {branch}" above the footer; on keeps the base in the switch tooltip. Escape restores the opening focus. No preference is saved. The selected row stays when switching, including Terminal. Off still lists Terminal, which starts a login shell in that folder and no agent. Lead has no switch and no Terminal row. With no agents, Task and Checkout still offer Terminal; only an empty Lead list opens Settings.
- **One per project**, enforced in core. If one already exists, the action selects it and focuses its shown terminal, including when Tab moved the picker to that project before confirmation.
- An agent CLI starts with no prompt in the repository root, Waiting until the author types. It gets the usual launch flags and environment: login-shell `PATH`, `PWD` set to the root, and the same `GIT_*` removals as worktree tasks. Codex's per-process trust override names that root and writes no global config. Terminal starts the login shell there instead, with no agent flags, activity, or usage source. Its card title is `Terminal <id>` until a manual rename.
- Checkout launch performs no base fetch, worktree allocation, preparation, setup onboarding, or journal entry. Opening the picker in worktree mode may already have started its best-effort base fetch; switching off does not wait for it. Shika creates or renames no branch. An agent checkout is still named from the first prompt and the CLI title, and manual rename still works. The New prompt works here too: it is the CLI's last argument and names only the card. A Terminal checkout is not named by shell commands.
- The card stays first in its project group. Line two shows the CLI mark, a checkout icon with tooltip "Runs in your checkout, no worktree", and the checked-out branch (short commit when detached). The terminal header shows the repository path and branch, read-only. Branch reads run off-thread on selection and Ready, not on a poll or every redraw.
- Status, notifications, elapsed timer, shell tabs, Switch agent, rename, diff stat, and Changes work as on ordinary cards. Shells and a switched CLI stay in the checkout. Create PR is unavailable: no button, and the shortcut/menu cannot publish it. The author's own git workflow applies.

### Diff and Close

Diff stat and Changes compare against **`HEAD`**, including non-ignored untracked files: uncommitted work only, including edits already present before launch. Committing clears those changes from the diff. Upstream comparison would include old unpushed commits; a start snapshot would add state for little benefit. This is a warning light for working-tree changes, not attribution to the agent. Reads are bounded to the repository root and never fall through to a surrounding repository on a missing or broken `.git`.

Close stops every session PTY and removes the card, with no git read or write: no dirty/unpushed gate, discard, push, worktree removal, or branch deletion. Idle Close is immediate even with dirty files or unpublished commits. Working or Asking opens **Stop the agent?**, a Yes/No question (`y`/`n`) behind the 300ms key guard; No or Escape cancels and restores focus. A Terminal checkout has no activity signal, so Close always takes that idle path and stops the shell at once, including a command still running in it. **Never offer Discard**: this is the author's own working copy, not a disposable worktree. Core refuses worktree-only discard, push, and branch-switch recovery APIs for this session.

Quit stops the session; it is not restored and never becomes a leftover. A Lead cannot start, list, read, send to, or close it; workers always use fresh worktrees and the doorbell ignores checkout sessions. Worktree tasks continue to use their own working trees, not checkout edits. Git's normal branch-occupancy checks keep a branch held by a worktree from being checked out here too.

## The base branch

`<start>` is the project's base branch:

- With a base `B` set: `refs/remotes/origin/B`, else `refs/heads/B`. If neither exists, New fails with "Base branch B not found." It never falls back to another branch.
- With no base set: `refs/remotes/origin/HEAD` when it is valid, then local `main`, then `master`, then the main checkout's HEAD as the last resort.

Before creating, Shika fetches only that branch (`+refs/heads/B:refs/remotes/origin/B`), best effort: no terminal prompt, no askpass, ssh in batch mode, and a 4 second cap. The fetch starts when the picker opens, and New waits for it rather than starting another. On any failure or timeout, New uses the ref it already has.

The Base branch dialog (Cmd+Shift+B, Agent > Base branch…, or a click on the branch in the project header; the shortcut aims at the clicked header's project, else the selected one, else the first) lists local heads and origin branches already on this machine and filters them as the field is typed. Up and Down move the highlight, and Enter saves it. A typed name that is not listed is fetched from origin first and saved only when that fetch finds it. `origin/dev` is saved as `dev`. Empty clears the base.

A running task keeps the full ref it started from, in memory and as `baseRef` in the journal. Changing the project's base later does not affect it.

## What a task compares against

The following rules apply to worktree tasks; [checkout sessions](#diff-and-close) use `HEAD` and never gate Close on git state.

The diff stat, Close's checks, and Create PR's default target use the task's `baseRef`. If it no longer resolves, or there is none (the HEAD fallback), they use the default branch: `origin/HEAD`, `main`, `master`, then the main checkout's HEAD, refusing when that checkout is on the task branch.

- **Dirty** means `git status --porcelain --untracked-files=normal` is not empty. The flag overrides a `status.showUntrackedFiles=no` in the author's Git config, which would otherwise call a tree of untracked files clean. The non-forced `git worktree remove` runs with `-c status.showUntrackedFiles=normal` for the same reason, so Git's own refusal sees them too.
- **Unpushed** means the branch has commits that are not on its upstream. A branch with no upstream is unpushed when it has commits that are in neither the base nor any remote-tracking branch.

Git reads for the diff stat use `GIT_OPTIONAL_LOCKS=0` and take no core lock.

## Push and Close

The discard/push rules below apply only to worktree tasks. Checkout sessions use [Stop only](#diff-and-close), never Discard.

Close task is available from the terminal header, the Agent menu, Cmd+Shift+W, or a card's right-click / Control-click menu. Every entry uses the same safe-close flow. The context menu targets the clicked card, not the current selection, and adds no always-visible card control. See [keyboard-flow.md](keyboard-flow.md#card-context-menu) for focus and dismissal.

- **A push does not finish a task.** A `git push` in a shell tab, or typed inside the agent CLI, leaves the card, the session, and the worktree in place. The user closes the task when they want it gone.
- **Nothing to lose closes immediately.** If the agent is idle, the tree is clean, and the branch is already on a remote or has no commits of its own, Close removes the card and the worktree without asking. A pushed branch stays. An empty draft branch is deleted.
- **Otherwise Close asks.** If the agent is working or blocked, the tree is dirty, or commits are unpushed, the dialog offers:
  - **Yes (`y`)** is the main action. With a clean tree and something to push, the question is "Push and close “{task}”?" and Yes runs `git push -u origin HEAD`, then removes the card and the worktree and keeps the local branch. A failed push keeps the card and shows the error. Otherwise the question is "Close “{task}”?" and Yes discards: stop every task PTY, `git worktree remove --force`, then `git branch -D`. Uncommitted files and unpushed commits are gone.
  - **Discard (`d`)**, offered only beside Push, discards as above instead of pushing.
  - **No (`n`)** cancels. Bare Enter does nothing, and the dialog ignores every key but Escape for its first 300ms. See [keyboard-flow.md](keyboard-flow.md#accidental-typing).
  - **Escape** is a silent alias for No. The shown tab stays, and focus returns to where the dialog opened. Cancelling does not open or select a shell.
- **Close shows its progress.** Stopping the PTYs and removing the worktree can take seconds in a large repository. From the moment that work starts until it returns, the card is dimmed and reads "Closing...", and the terminal fades behind "Closing..." instead of showing the CLI's exit line. On success the card shrinks, fades, and collapses its row; on failure the card and terminal come back and the error is shown. The app finds the card again by session id when the work returns, since card positions can change while it runs. Reduce Motion skips the animation. The motion values are in [DESIGN.md](../design/DESIGN.md) under Motion; the code is `Shika::finish_close` and `Shika::depart` in `crates/shika/src/close.rs`, `departing_view` in `column/projects.rs`, and `closing_terminal` in `terminal_side/mod.rs`.
- **A Lead can ask.** `shika close <task>` on a worker it started runs this same flow: closed at once where Close would not ask, otherwise this dialog for the author, with the Lead's command blocking on their choice ([shika-cli.md](shika-cli.md#shika-close-task)). Cancelling returns focus to the Lead.
- **Close never commits.** The only path that commits for the user is the confirmed Create PR flow in [publishing.md](publishing.md).
- **Branch identity.** Discard and Push act only on the task's own branch. External renames are followed as described in [branch-naming.md](branch-naming.md#external-branch-renames). After a real branch switch, Close offers the separate recovery in [branch-switch-close.md](branch-switch-close.md).

## Quit, crash, and leftovers

- Cmd+Q, Shika > Quit Shika, and the window close button ask **Quit Shika?**. Yes (`y`) confirms after the 300ms key grace; bare Enter, repeated Cmd+Q, and a modified `y` do nothing. Escape or No, keep working (`n`) restores the previous dialog and its focus; Yes, quit confirms. Busy short operations refuse Quit until they finish. Confirmation cancels preparation with worktree preservation, checkpoints small recovery hints off-thread, then stops PTYs. A checkpoint failure keeps the app open with an error. Force quit/crash cannot be guarded. Shika never deletes work on its own.
- `worktrees.json` journals `{ projectId, branch, path, baseRef?, startedByLead?, recovery? }`. `recovery` is only `{ cli, startedMs, conversation?, title? }`: agent id, launch epoch, exact conversation id when found, and the task name at confirmed quit. The launch hint is written before PTY spawn and replaced on Switch agent. No transcripts or terminal buffers, no new data file, process, watcher, or polling. Removal of the task/journal entry removes its hint; the CLI's own history remains under its own retention rules.
- On the next launch, journaled worktrees with no live session are listed as leftovers. Each has **Reopen** and **Remove worktree**. `j`/`k` chooses, Enter inspects Reopen, `d` opens the Remove question, and Yes (`y`) removes. A missing path can still be forgotten.
- Worktrees still being prepared are not leftovers; see [worktree-preparation.md](worktree-preparation.md).

### Reopen an unfinished task

Reopen checks the original project and worktree in the background, then offers enabled/installed agents. The previous agent is selected when available. Yes (`y`) resumes the agent if its exact conversation is available, otherwise starts fresh (or opens a login shell for Terminal); a separate Start fresh button (`f`) is available when resume is offered. Bare Enter does not launch. No (`n`) or Escape returns to the leftovers list. Selecting another agent starts a fresh conversation in the same worktree.

The small hint discovers ids only at confirmed quit or explicit Reopen, from metadata tied to that worktree and launch epoch: Claude/Pi filenames, Cursor's bounded `meta.json`, Codex's local thread index (excluding known subagents), and Antigravity's conversation summaries (excluding subagents). No conversation content is read or copied. Saved ids must still belong to that cwd. Missing/changed/unreadable formats, deleted history, an unavailable original CLI, and legacy entries without hints offer fresh-agent recovery instead. A force quit may lose the latest display name, but the pre-spawn hint still enables best-effort discovery. Codex recovery needs its thread index; no full historical scan is added.

Core rechecks under the operations lock before launch: journal ownership, not live or preparing, a real directory and gitfile, registration, exact Git root, matching common directory, admin backlink, and the task's branch identity. External renames are followed only with the existing reflog proof; branch switches, detached HEAD, broken/redirected `.git`, symlink paths, and detached Lead leftovers are refused without modification. Re-add a removed project first. Existing files, staged changes, commits, branch and base stay. No fetch, setup, checkout, reset, cleanup, or automatic renaming. The recovered card is author-owned, with one agent terminal and no old Lead-control environment. A failed spawn leaves the hint available for retry. If the CLI itself refuses resume after starting, its exited card and worktree stay; **Start fresh…** opens Switch agent with an empty prompt, rather than silently discarding context or looping.

Recovery is explicit, not automatic session restoration. Lead recovery and checkout sessions retain their own lifecycles. New still creates a fresh task.

## Code map

| Where | What |
| --- | --- |
| `shika-core/src/worktree/` | `create_draft`, `resolve_base`, `configured_ref`, `known_branches`, `fetch_target`, `fetch_branch`, `is_dirty`, `git_state`, `diff_stat`, `push`, `remove_worktree`, `remove_draft`, and the journal (`Journal`) |
| `shika-core/src/lib.rs` | `Core::add_project`, `project_base`, `project_branches`, `prefetch_base`, `create_session`, `session_git_state`, `session_diff_stat`, `session_close`, `session_discard`, `session_push_and_close`, `leftovers_list`, `leftover_remove` |
| `shika-core/src/recovery.rs`, `shika/src/recovery.rs` | `leftover_recovery`, `reopen_leftover`, `checkpoint_sessions`; Quit confirmation, recovery dialog and launch routing |
| `shika-core/src/session.rs` | `SessionKind::{Task, Checkout, Lead}`, `Session::is_checkout`; checkout sessions own no git state |
| `shika-core/src/lib.rs` | `create_checkout_session`, `checkout_session`, `checkout_head`, `session_stop_checkout`; checkout guards for naming, diff baselines, publishing, and worktree-only Close APIs |
| `shika-core/src/worktree/branch.rs`, `worktree/task_diff.rs`, `diff/` | `checkout_head`, bounded repository-root reads, and `HEAD` diff comparison |
| `shika/src/control/tasks.rs` | Lead visibility and targeting exclude checkout sessions |
| `shika/src/checkout.rs` | `new_in_checkout`, `start_checkout`, existing-card focus, selection/Ready branch-read coalescing |
| `shika/src/main.rs`, `launch/mod.rs`, `card.rs`, `close.rs`, `overlay.rs`, `model.rs`, `shortcuts.rs` | `NewInCheckout`, `PickerMode::Checkout`, `Launch::Checkout`, `Overlay::CheckoutClose(CheckoutCloseDialog)`, checkout-first ordering, and rebindable `newInCheckout` chord |
| `shika-core/src/projects.rs` | `projects.json` |
| `shika-core/src/pty.rs`, `path_env.rs` | Child environment and the login-shell `PATH` |

## Guardrails

- Test only with disposable repositories, local bare remotes, and `--data-dir`. Never against personal projects or the normal app data.
- A change to what counts as dirty, unpushed, or "nothing to lose" changes what Close may delete. Add a regression test for each case it touches, including a branch with no upstream.
- Do not add automatic cleanup, implicit worktree reuse for New, or a fallback to a different base branch. Reopen must prove journal and Git identity, retain the recorded base, and never rerun setup.
- Checkout regression tests must prove no git writes on dirty Close, no branch rename, one-per-project enforcement, `HEAD` diff isolation, and Lead refusal. Keep native acceptance separate in `MANUAL_CHECKS.md`.
- Update this guide and the short [AGENTS.md](../AGENTS.md) handoff when the behavior changes.
