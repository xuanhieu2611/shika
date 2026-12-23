# Using Shika

The user guide: what Shika does on your machine, every shortcut, and the everyday workflows. Each section links to the feature guide that holds the full rules. The [website guide](https://useshika.com/guide/) is the illustrated walkthrough.

> [!NOTE]
> Shika is early-stage, macOS-only software. Bugs and incomplete workflows are tracked in [MANUAL_CHECKS.md](../MANUAL_CHECKS.md); a passing test suite does not establish every GUI check.

## How it works

1. **Add a project.** Press Cmd+O and pick a Git repository. A nested folder becomes the repository root.
2. **Start an agent.** Press Cmd+N and pick a CLI. Shika creates a fresh branch and worktree under that repository's `.worktrees/`, started from the project's base branch (Cmd+Shift+B changes it).
3. **Write your prompt** in the terminal. The first prompt names the task and branch.
4. **Switch between tasks** with `j` / `k`. Enter focuses the terminal; Ctrl+Q returns to the cards. Ready means the agent finished its turn, so check the terminal for its result.
5. **Review and ship.** Press Cmd+T for a shell in that task's worktree. Test there, then commit and push yourself, or press Cmd+Shift+P to create a PR.
6. **Close the task** with Cmd+Shift+W.

One terminal is visible at a time; hidden task terminals keep running. Projects persist, live sessions do not restore (a project's Lead comes back resting, ready to resume), and quitting leaves worktrees for explicit cleanup on the next launch. App data lives in `~/Library/Application Support/com.hieule.shika/`. See [tasks and worktrees](tasks-and-worktrees.md) for the full lifecycle.

Starting a task moves its project to the top. It stays there when you close its last task, until another project moves above it. This order lasts until you quit Shika; the saved project order is unchanged.

## Keyboard shortcuts

On the cards (the column has focus):

| Keys | Action |
| --- | --- |
| `j` / `k` or the arrows | Move between cards |
| Enter | Focus the selected terminal, or resume a resting Lead |
| Right-click a card | Rename task or Close task |

App shortcuts (shown for the default Native style):

| Keys | Action |
| --- | --- |
| Ctrl+Q | Return from the terminal to the cards |
| Cmd+O | Add a project |
| Cmd+N | New agent in the selected project |
| Cmd+Shift+N | New Agent in Checkout, or focus its existing checkout card |
| Cmd+L | New Lead for the selected project, or resume its saved Lead |
| Cmd+] / Cmd+[ | Next / previous agent |
| Cmd+T / Cmd+W | Add a shell tab / close the selected shell tab |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab |
| Cmd+1 to Cmd+9 | Jump to a tab (Cmd+1 is the agent) |
| Cmd+Shift+P | Create PR |
| Cmd+Shift+A | Switch agent: start another CLI in the same worktree |
| Cmd+Shift+B | Change the project's base branch |
| Cmd+Shift+R | Rename the task (not its Git branch) |
| Cmd+Shift+W | Close the task |
| Cmd+B | Hide or show the column |
| Cmd+Option+B | Open or close the Changes panel |
| Cmd+Shift+U | Open Settings on Usage, or close it |
| Cmd+, | Settings |

Settings > Keyboard can change the New Agent in Checkout, Changes panel, and Usage chords, and can point Cmd+1 to Cmd+9 at agents (the Nth card in the column) instead of tabs. Typing in a terminal or text field never runs card keys, and a stray click never moves focus out of the terminal. Confirmation dialogs are yes/no questions: press `y` to confirm and `n` (or Escape) to cancel, as in other Mac apps. Bare Enter never confirms, and a dialog ignores keys for its first 300ms. Contributor details are in [keyboard flow](keyboard-flow.md).

### Shortcut style

Choose **Settings > Keyboard > Shortcut style**. **Native** is the default. **Prefix** replaces Cmd+N and Cmd+W with two-key sequences. Other shortcuts, menus, and mouse controls stay the same. Press and release Ctrl+B, then press the next key:

| Sequence | Action |
| --- | --- |
| Ctrl+B, then `n` | Open New agent |
| Ctrl+B, then `x` | Close the selected shell tab. The pinned tab and task stay open. |
| Ctrl+B, then Ctrl+B | Send one Ctrl+B to the focused terminal, for a shell binding or a nested tmux session |

Escape cancels a pending prefix. An unrecognized key cancels it and still goes to the focused view. The hint also disappears after two seconds, on a click, or when focus changes. Prefix works on the cards, in the terminal, and in Changes, not in dialogs or text fields. From Lead chat, use Ctrl+Q to go back to the cards first.

## Supported agents

Shika finds each CLI through your login shell's PATH, including when launched from Finder. Your CLI subscription or provider charges still apply.

| Agent | Command | Launch arguments |
| --- | --- | --- |
| Claude Code | `claude` | `--dangerously-skip-permissions` |
| Codex | `codex` | `--dangerously-bypass-approvals-and-sandbox` |
| Cursor CLI | `agent` | `--yolo --trust --sandbox disabled` |
| Pi | `pi` | `--approve` |
| Antigravity CLI | `agy` | `--dangerously-skip-permissions` |

> [!WARNING]
> These presets launch each CLI in an automatic approval mode. Claude Code, Codex, Cursor CLI, and Antigravity CLI bypass permission prompts or sandboxing, so agents can run commands with your user account's access. A worktree separates Git edits; it does not restrict access to files, credentials, or the network. Use Shika in projects you trust and review the agent's changes.

Settings > Appearance > Background image puts a picture of your own behind the glass, in place of the desktop: choose a file, pick an effect (None, Dither, ASCII, Halftone, or Scanlines), and Adjust to drag and zoom the crop. Background opacity sets how much of it shows, and Apply to picks the sidebar alone or the sidebar and terminal. Choosing an image at 100% opacity lowers it to 70% so the image shows. Shika keeps its own copy, so moving the original changes nothing.

Antigravity CLI runs tasks, checkout sessions, and a Lead's workers. It is not offered as a Lead. Shika trusts the task's folder for that session only, through `--settings`, and does not change your saved Antigravity settings.

Settings > Agents turns each CLI on or off for New. [Switch agent](agent-switch.md) (Cmd+Shift+A) starts a different CLI in an idle task's worktree, to continue the work or review it.

## Start with a terminal

Choose **Terminal** at the bottom of the New agent picker to open your login shell without starting an agent. With **Create worktree** on, it uses a fresh worktree, the same optional setup, and the safe Close. With the switch off, it opens in the project folder on the branch already checked out. It is available even without agents installed. A worktree Terminal gets a generated name; Cmd+Shift+R renames its display name, not its branch. Shell commands never trigger agent status, naming, or completion notifications.

Changes and Create PR still work. Cmd+Shift+A starts an agent later in the same task, keeping your original terminal as a Shell tab. After quitting, Leftover worktrees > Reopen > Terminal opens a fresh shell without rerunning setup or restoring old programs. See [Terminal tasks](terminal-tasks.md).

## An agent in your checkout

In **New agent** (Cmd+N), turn off **Create worktree** in the footer to run directly in the repository folder you added. Click the switch or its label, or press Space. The picker shows the current branch; Tab changes projects. Cmd+N defaults to creating a fresh worktree each time, and the switch is not a saved preference. Terminal stays in the list: choose it for a login shell and no agent.

**Cmd+Shift+N** or **Agent > New Agent in Checkout** opens the same picker with the switch off. There is one checkout session per project, so invoking that shortcut again focuses the existing card; starting from New with the switch off also focuses an existing checkout rather than creating another.

The checkout card sits first in its project and shows a checkout icon and the current branch. It runs directly in your folder, with no new branch or setup. It is not read-only: the agent can change your files. Shell tabs, Switch agent, and rename work normally, but Shika never renames your branch or offers Create PR here. Diff stat and Changes show uncommitted changes against `HEAD`, including edits already present at launch. Close only stops the agent and shells, asking **Stop the agent?** (Yes or No) if a turn is active or blocked; it never discards files or deletes branches. Quit leaves no leftover. See [checkout lifecycle](tasks-and-worktrees.md#checkout).

## The Lead

Press Cmd+L to start a Lead for the selected project: one of your CLIs that you talk to, which starts up to four ordinary worker cards, waits for them, reads their reports, and brings back what needs your decision. It opens Create PR and Close dialogs for its workers, and you confirm every one. Every Lead is a native chat that shows only your messages and its final answers, whichever CLI runs it. Closing a Lead stops it and keeps its conversation, so it rests in the column and resumes on Enter or Cmd+L. See [Lead agent](lead-agent.md) and [Lead chat](lead-chat.md).

## Worktree preparation

The first **New** for an unconfigured project offers detected files and install commands. Choose **Save, approve and start** to prepare this and future agents automatically, **Customize setup…** to edit, or **Start without setup**. Shika remembers the choice per project; adding a project runs nothing. Existing configurations use the normal approval dialog.

For later changes, open **Settings > Projects**, then choose that project's **Worktree setup…** to configure files to copy, setup commands, and a timeout. With no saved configuration, Shika prefills an unsaved draft with existing ignored root `.env` / `.env.local` files, the literal ignored paths a root `.worktreeinclude` lists, an npm, pnpm, Yarn, or Bun installer when package metadata is unambiguous, and `pod install` for a root or `ios/` Podfile. For pnpm, Yarn, and Bun projects with an installed `node_modules`, it also turns on **Clone node_modules**, which gives each task a copy-on-write clone of the main checkout's `node_modules` before the install runs, when package files match. Review, edit, or remove suggestions before saving; nothing runs automatically. Save creates `.shika/worktrees.json` in that project's main checkout. Opening or cancelling setup creates nothing; saving does not run commands or grant launch approval. Disable setup removes the configuration for future tasks, without changing running tasks.

You can also create the same file yourself:

```json
{
  "copy-files": [".env.local"],
  "setup-worktree": ["npm ci"],
  "timeout-seconds": 600
}
```

Once the agent starts, **Cmd+T** opens a shell in its worktree. Run your dev command (for example, `npm run dev`), then Cmd-click the localhost URL. Shika does not start servers automatically.

Use your project's own commands. Copied files must already be ignored by Git on both the main checkout and the task's base. Shika asks for local approval, and asks again when the configuration changes. Setup commands are trusted code, run with your account's access. See [worktree preparation](worktree-preparation.md) for progress, cancel, retry, and cleanup rules.

## Renaming a task

Right-click a card and choose Rename task, or press Cmd+Shift+R. Your name takes priority over automatic card titles and becomes the next Create PR title default. Renaming does not change the Git branch, worktree, existing commits, or existing PRs. Automatic branch naming continues independently. See the [task-name FAQ](task-names.md) for examples and exact effects.

## Creating a PR

Create PR (Cmd+Shift+P) previews every non-ignored change, an editable title, and an optional description. Confirm it, and Shika stages, commits if needed, pushes, and creates a GitHub PR targeting the task's original base. Leave the description empty and the PR body comes from the commit messages. It requires `gh auth login` and never merges. Afterwards the card shows the PR's checks. See [confirmed PR publishing](publishing.md) for behavior, rationale, and troubleshooting, and [PR checks on the card](pr-checks.md) for the checks mark.

## Closing a task

For worktree tasks, Close asks before discarding uncommitted work or unpushed commits, and offers push when the tree is clean. A `git push` keeps the card open, and Close never commits. A clean idle task on its own branch closes immediately. After a branch switch, Close can verify both branches and remove the worktree while keeping both local branches; unsafe or unverifiable work blocks that. See [branch-switch close](branch-switch-close.md) for the safety rules.

## Changes and usage

Cmd+Option+B opens a read-only diff of the selected task beside the terminal; see [Changes panel](changes-panel.md). Cmd+Shift+U opens Settings on Usage. Subscription limits show Claude Code and Codex five-hour/weekly percentages and reset times when available. Claude updates after activity in a Shika terminal; Refresh limits (`r`) checks Codex without a model turn. Missing or expired observations are unavailable, not zero; these are snapshots, not live balances. See [subscription limits](subscription-limits.md).

Below them are local Claude Code and Codex token totals by week, month, or year, independent of subscription allowances; see [token usage](token-usage.md).
