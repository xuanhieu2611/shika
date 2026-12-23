# Contributing to Shika

Shika is a macOS app written in Rust with GPUI. It launches existing coding-agent CLIs in isolated git worktrees. Small, focused issues and pull requests are welcome.

## Orientation

Start with [AGENTS.md](AGENTS.md) for the codebase map, guardrails, and toolchain traps. Read the [product principles](#product-principles) and [non-goals](#not-planned) below before proposing a feature. Before UI work, read [design/DESIGN.md](design/DESIGN.md).

Feature guides explain what changed, why, implementation symbols, debugging, and safe extension:

| Working on | Read first |
| --- | --- |
| Worktree creation, checkout sessions, base branch, dirty and unpushed checks, Close, or leftovers | [Tasks and worktrees](docs/tasks-and-worktrees.md) |
| Agent state, elapsed timers, notifications, or activity-based Close checks | [Agent activity and elapsed turns](docs/agent-activity.md), including its [debugging playbook](docs/agent-activity.md#debugging-playbook) |
| Claude Code and Codex token totals, or Settings > Usage | [Token usage](docs/token-usage.md) |
| Worktree setup, first-New onboarding, suggestions, local files, approval, cancellation, or retry | [Worktree preparation](docs/worktree-preparation.md): [evolution and rationale](docs/worktree-preparation.md#how-the-feature-evolved), [state routing](docs/worktree-preparation.md#configuration-consent-and-onboarding-state), and [contributor guide](docs/worktree-preparation.md#contributor-guide) |
| Command shortcuts, focus restoration, or selected-row scrolling | [Keyboard flow](docs/keyboard-flow.md) |
| The read-only diff beside the terminal, its refresh, caps, or width | [Changes panel](docs/changes-panel.md) |
| Manual task names and their effects on Git/publishing | [Manual task names](docs/task-names.md) |
| Task titles and branch names from CLI metadata | [Branch naming](docs/branch-naming.md) |
| Close after the user switched branches | [Branch-switch close](docs/branch-switch-close.md) |
| Sparkle updates, the release feed, or signing keys | [Software updates](docs/updates.md) |
| Agent and shell tabs, PTY ownership, or hidden terminals | [Terminal tabs](docs/terminal-tabs.md) |
| Create PR, recorded-base targeting, commit/push, or publishing retries | [Confirmed PR publishing](docs/publishing.md), especially its [debugging playbook](docs/publishing.md#debugging-playbook) and [contributor guardrails](docs/publishing.md#contributor-guardrails-and-extension-points) |
| Switching an idle task to another CLI in the same worktree | [Switch agent](docs/agent-switch.md) |
| The CI checks mark on a card after Create PR | [PR checks on the card](docs/pr-checks.md), especially its [debugging playbook](docs/pr-checks.md#debugging-playbook) |
| The Lead agent, or the `shika` command it runs | [Lead agent](docs/lead-agent.md) and the [command reference](docs/shika-cli.md), especially its [checklist for adding a command](docs/shika-cli.md#adding-a-command) |
| The `shika-core` crate: `Core`, sessions, worktrees, PTYs, or the control protocol | [Crate README](crates/shika-core/README.md) |

[MANUAL_CHECKS.md](MANUAL_CHECKS.md) records integrated acceptance evidence and remaining checks. [Terminal checks](crates/shika-terminal/MANUAL_CHECKS.md) cover the terminal-specific matrix. Passing unit tests do not establish every native GUI behavior. Machine-local temporary evidence is not a prerequisite for contributing; use the versioned tests and each guide's isolated reproduction steps.

## Product principles

These hold for every feature. A change to one is a decision for the maintainer, so open an issue first.

- **A Mac app for coding-agent tasks.** It is not a terminal multiplexer or an editor. The Lead-only chat is the approved messaging exception. Pure Rust on GPUI, with no web view.
- **Bring your own CLI.** Shika launches Claude Code, Codex, Cursor CLI, Pi, or Antigravity CLI with the user's own login and plan. It does not call a model API.
- **Workers use the real terminal.** Ordinary tasks retain the CLI UI. Claude Code, Codex, Pi and Cursor CLI Leads use the approved final-only native chat and question channel; its lifetime history is the narrow exception described in [Lead chat](docs/lead-chat.md). Antigravity CLI runs tasks only. Another CLI joins only after its own adapter passes acceptance.
- **No per-tool approval prompts from Shika.** Each CLI starts in its automatic approval mode, using flags checked against its `--help` (see [AGENTS.md](AGENTS.md#clis-and-launch-arguments)). This does not waive explicit author confirmation for trusted repository setup, publishing, or destructive cleanup; Shika does not silently authorize those operations.
- **One fresh worktree per task.** The one exception is a single [checkout session](docs/tasks-and-worktrees.md#checkout) per project, which owns no git state. Tasks in a repository are independent. New never reuses worktrees or merges between agents. Explicit [Reopen](docs/tasks-and-worktrees.md#reopen-an-unfinished-task) continues an unfinished task in its owned worktree, with no automatic session launch.
- **The Lead is a manager, not a micromanager.** The author is the CEO, the Lead briefs workers and reads their own reports, and quality rests on the repository's CI and the author's testing. See [Lead agent](docs/lead-agent.md#the-lead-is-a-manager).
- **The user owns git.** Shika never commits or pushes on its own. A push does not close a task, and Close asks before anything is lost. Create PR commits only after an explicit confirmation.
- **Grouped by project, one terminal on screen.** Projects and their task cards in one column, with the selected task's terminal or a chat Lead's chat beside it. On request, a read-only Changes panel shows that task's diff right of the terminal. It is for reading what an agent changed, not a second terminal or an editor.
- **Keyboard first.** Every workflow works without the mouse, and typing in a terminal never triggers app keys.
- **Nothing hidden.** No telemetry, no accounts, and no global hooks or edits to another tool's configuration.

## Not planned

Open an issue before working on any of these:

- Windows, Linux, web, or phone builds.
- Accounts, sync, or telemetry.
- Merging PRs, managing reviews, or review comments. The card's PR checks mark is read-only; listing, re-running, or cancelling checks is management.
- Reusing or archiving worktrees, or a CLI's own worktree flag.
- Worker/closed-task conversation history or a browser of closed tasks. Lead lifetime chat is the approved exception.
- More than one visible terminal, or splits between terminals.
- A code editor.
- Editing, staging, or reverting from the Changes panel.
- Installing the CLIs.
- Chat outside the approved Lead interface, or replacing worker CLI question widgets.
- Closing a card automatically after `git push`.

## Development

### Build from source

You need macOS 13 or later, Rust, full Xcode (not only Command Line Tools), and at least one supported CLI, installed and signed in. GPUI is pinned in [Cargo.toml](Cargo.toml); keep that revision unless the change explicitly upgrades it. Runtime Metal shaders mean you don't need Xcode's separate Metal Toolchain component. Do not copy GPL code from Zed's terminal crates.

```sh
git clone https://github.com/xuanhieu2611/shika.git
cd shika
source "$HOME/.cargo/env"
./scripts/bundle-app.sh
open target/release/Shika.app
```

Local bundles are ad hoc signed, with the bundle ID `com.hieule.shika.dev`, so they ask for macOS permissions separately from an installed release. They still read and write the normal app data directory unless you pass `--data-dir`.

### Checks

Before submitting a change, run:

```sh
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
./scripts/bundle-app.sh --debug
```

> [!IMPORTANT]
> Never run automated UI checks against your normal app data. Use disposable repositories and a fresh data directory:
>
> ```sh
> open -n target/debug/Shika.app --args --data-dir /absolute/path/to/test-data
> ```

Never test worktree deletion against personal projects. Confirm Shika's own window is in front before sending keystrokes. A `cargo run` launch does not prove Finder PATH discovery. See [terminal checks](crates/shika-terminal/MANUAL_CHECKS.md) and the [acceptance record](MANUAL_CHECKS.md).

### Pull requests

Describe what changed, why, and how it was verified. Include a screenshot for visible UI changes. Check the product principles and non-goals above before adding features. Update the matching feature guide and the short AGENTS.md handoff when behavior, ownership, or a toolchain trap changes. Update the [user guide](docs/using-shika.md) when user-visible behavior changes. Record actual acceptance results separately from intended behavior; do not turn an unchecked GUI item into a pass based only on implementation or unit tests.

## License

Contributions are made under the project's MIT license. Keep third-party license notices with bundled assets.
