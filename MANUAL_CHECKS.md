# MVP acceptance checks

Use a built .app opened with open, an isolated --data-dir, disposable repositories, and local bare remotes. Inspect Shika's own foreground window before synthetic input.

## Antigravity CLI, 2026-12-23

Checked without the GUI, with the installed and signed-in Antigravity CLI 1.6.3 in disposable repositories. Real pty probes covered the trust dialog, session-only trust, OSC 7501 reports, an Escape interrupt, resume, an unknown conversation id, and hangup (it exits in about 0.6 seconds). A temporary test, not kept, joined Shika's core, terminal and activity code:

- [x] A prompt at launch: no trust dialog, no permission prompt, the file was written, Working to Ready with one notification, and no Asking during sign-in.
- [x] The branch and title came from `agy`'s own session title.
- [x] After a quit checkpoint, Reopen found the exact conversation and `agy` showed it.
- [x] `~/.gemini/antigravity-cli/settings.json` was unchanged by these launches.

Unit tests cover the arguments, the title and conversation reader with and without a WAL, status reports across chunk boundaries, and the sign-in rule. Not yet run natively in a built app:

- [ ] New (`5`), checkout mode, and Switch agent to and from Antigravity CLI; the arch mark on the card in light, dark and glass.
- [ ] New Lead does not list it, and `shika new --cli antigravity` from a Lead starts a worker that reports.
- [ ] A question or plan review inside a turn shows Asking with one notification.
- [ ] Signed out: the card shows the sign-in screen and does not stay Working.
- [ ] Close and Quit leave no `agy` process.

## Prompt field in the New picker, 2026-11-19

Checked in a debug bundle opened with `open -n` and an isolated `--data-dir`, on a disposable repository with no setup config, using synthetic keys after confirming Shika was frontmost:

- [x] Cmd+N opens New with the prompt field focused (focus border, caret, placeholder) above the rows, and the footer reads `↵ start`, `⇧↵ new line`, `esc cancel` beside Create worktree.
- [x] Typing `j`, `k`, and a digit after text goes into the field; Shift+Enter adds a second line and the field grows; Down moves the selected row to Terminal, which dims the text and keeps it.
- [x] Up back to Claude Code and Enter: the card was named from the prompt's first line at once, the branch renamed to `reply-with-just-the-word-ok-joke-free`, and Claude Code received the prompt (it stopped on its first-run trust check for the never-trusted repository, so the card showed Asking).

Unit tests cover the trimmed prompt, Terminal ignoring it, the key split, the seeded first submission for tasks and checkouts (`launch::tests`), and the prompt as each CLI's last argument in core (`tests::sessions`, `tests::checkout`). Not yet run natively:

- [ ] With configured setup: type a prompt, start, walk away; the CLI starts with the prompt after setup, the card turns Working, then Ready with one notification.
- [ ] Checkout mode (Cmd+Shift+N) with a prompt; empty prompt still starts Waiting; number keys and Space on an empty field; a prompt starting with `-` shows the refusal under the field and starts nothing.
- [ ] First-New setup review: Cancel returns to the same picker and text; Start without setup and Save, approve and start pass the prompt. Retry after a failed setup reuses it. A failed start without setup refills the next picker.
- [ ] IME composition in the field, light theme, glass, and a long prompt that scrolls.

## New picker: select, then start, 2026-11-19

After the author tried the prompt field: a number key started the agent before the prompt was written. Checked in a debug bundle opened with `open -n` and an isolated `--data-dir`, on a disposable repository, with synthetic keys after confirming Shika was frontmost:

- [x] The field is two lines tall with `⇧↵` new line in its corner; the header shows `tab` project; the footer has Create worktree, Cancel `esc`, and the primary "Start Claude Code" `↵`.
- [x] Typing a prompt dims Terminal (its number cap and name) to "Clear the prompt to choose"; the agent rows stay as they are.
- [x] With the field empty, `3` selects Cursor CLI and the button reads "Start Cursor CLI"; nothing starts.
- [x] `5` selects Terminal (placeholder "Type a prompt to start an agent instead.", button "Start Terminal"); typing then moves the selection to Claude Code and closes Terminal.

Unit tests cover the Terminal rule and arrow skipping (`launch::tests`). Not yet run natively:

- [ ] A single click on a row selects it and keeps typing in the field; a double click starts it; a click on the closed Terminal does nothing; the Start button starts the selected row.
- [ ] Clearing the field makes Terminal available again without selecting it; Up/Down skip Terminal while the field has text.
- [ ] Lead picker (no saved Lead): number keys select, Enter or Start starts; the base-branch fact sits left of the buttons.
- [ ] Light theme and glass.

## New worktree index refresh, 2026-11-19

Measured with git 2.50.1 on a synthetic 50,000-file repo (396 MB), reading with `GIT_OPTIONAL_LOCKS=0` as the diff stat does: `git diff --numstat HEAD` took 0.13 to 0.34s in an unrefreshed new worktree on every read, and 0.09s after the refresh. The refresh with its wait took about 0.85s (0.16s refresh, about 0.5s wait). Unit tests cover the refreshed index and a failing refresh (`worktree::tests`, `tests::sessions`). Not yet run natively:

- [ ] In a built app on a large real repository, time the first diff stat and the first Changes read of a new task against a build without the refresh, and the time from New to the CLI prompt with and without it.

## Lead chat queued messages, 2026-11-12

Unit and GPUI tests cover the routing, order, refusal, restore and doorbell gate (`lead_chat::queue`, `lead_chat::queue_tests`, `control::tests`). Not yet run natively with an isolated `--data-dir`:

- [ ] While the Lead works (for example a `shika wait`), type and press Enter twice with different text: both appear as "Queued" bubbles right-aligned under the history, the composer is empty and stays editable, and Stop and Escape still stop the turn.
- [ ] At Ready, exactly the first goes (its real bubble appears in the history, the card goes Working with a new clock and notification), the second waits for the next Ready, and order is kept. A refusal (for example while a Lead dialog is open) keeps the message queued.
- [ ] A worker settling while messages are queued does not ring the doorbell until they have been delivered.
- [ ] Stop the Lead with messages queued: the Stop dialog says they return to the composer; after Stop and Resume they are in the composer ahead of any draft, separated by blank lines.
- [ ] Cmd+Q and Forget (and Remove project) with messages queued show the warning sentence in the Yes/No dialog; No keeps them.
- [ ] Queued bubbles are legible and distinct from sent bubbles in Shika Light and Dark, a few catalog themes, and with sidebar-and-terminal frost.

## Subscription limits

- PASS: formatting, strict workspace/all-targets Clippy, debug build, and parallel workspace tests: 777 passed, one existing ignored, with the documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` excluded. An earlier unfiltered run failed only that existing PATH expectation. Fixtures cover quota parsing/non-regression/expiry, configuration bounds and launch epochs, settings composition/padding/no writes, failed-spawn registration, positional-prompt order, token-receipt isolation, coalesced metadata-only RPC, timeout, quit cancellation and child reaping.
- PASS (built binary): the internal status-line entry point preserved exact synthetic delegated stdin/stdout and saved only private numeric five-hour/weekly observations. Installed CLI help confirms Claude's `--settings <file-or-json>` and Codex app-server's `--listen stdio://`.
- PASS (installed Codex, signed out): an empty disposable HOME/CODEX_HOME accepted the production initialize/initialized and `account/read` sequence and returned no account. The child was killed/reaped. No rate-limit request, login, thread or turn was sent. This is not authenticated quota validation.
- PASS (limited native visual): a uniquely identified ad hoc scratch bundle, with an unconditional launcher and temporary startup hook hard-coded to disposable app data and provider roots, rendered unavailable and synthetic populated quotas in Shika Light, Shika Dark and derived Dracula. Neutral bars, percentages, local reset times, observation age, Usage-only key hints and fixed footer are visible. The token bar chart was given explicit fixed dimensions after this exposed its intrinsic-width collapse. No normal data, account, real agent task or inference was used. Scratch hooks/binaries were removed; the normal binary was rebuilt. Captures stayed outside the repo. This establishes visual rendering, not end-to-end provider delivery.
- [ ] Authenticated Claude status-line delivery with an existing custom command, padding, disabled/managed settings and older clients; account-tier windows and percentages against the provider UI; a native Lead alone correctly supplies no Claude status-line observation.
- [ ] Authenticated Codex rate-limit replies, supported account types, model-specific/unknown windows, login changes and failure states. Configuration roots are not account identity: external switches are not continuously detected; verify the documented latest-launch and snapshot limitations.
- [ ] Pointer and `r` refresh, shortcut/opening-focus restoration, closing/reopening during a read, minimum-size scrolling, many configuration roots, expired windows and errors in the native app; glass and Reduce transparency. Synthetic keystrokes were blocked by macOS Accessibility permission, so startup fixtures do not establish these paths.
- [ ] Native CPU/RSS, startup/PTY latency and idle wakeup measurements with real CLIs. Bounded fixtures and no idle timer do not prove zero overhead.

## 0.11.3 release validation, 2026-10-29

- PASS: formatting, strict workspace/all-targets Clippy, bundled dependency notices, and parallel workspace tests: 765 passed, one existing ignored, and the documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` excluded.
- PASS: `scripts/release-app.sh` built 0.11.3 (build 14) with `com.hieule.shika` and Sparkle, signed, notarized, and stapled the DMG. Gatekeeper accepted it as Notarized Developer ID; strict nested signature verification passed. No bundled file contains the release Mac's home or checkout path.
- PASS: `scripts/appcast.sh` signed and verified the feed above published build 13. Feed version, enclosure URL, EdDSA signature presence, and final DMG length match the release.
- Packaging validation does not establish installed-app update/relaunch or the remaining native acceptance checks below. No normal app data or authenticated agent session was used.

## Upstream GPUI v1.25.3 and modal dimming

- PASS: both GPUI dependencies now pin upstream stable `v1.25.3` (`8dd255c3eafb5231056fe4e6f601cedd011f1c93`), which contains the merged source-over alpha fix #65571. Dependency notices regenerated.
- PASS: formatting, strict workspace/all-targets Clippy, debug bundle build, and parallel workspace tests: 757 passed, one existing ignored, with the documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` excluded. An unfiltered run failed only that test because Claude resolves to `/opt/homebrew/bin/claude`, not its expected `.local/bin/claude`.
- PASS (unit): modal scrim policy covers Settings sections remaining undimmed, a pointer menu remaining undimmed, and picker/checkout Close/Quit dimming. Existing catalog theme tests pass. These are not native visual acceptance.
- [ ] In a built app with disposable data, verify selected-card glass washes over bright wallpaper after the upstream switch, including Reduce transparency.
- [ ] Verify the single full-window scrim behind dialogs and the picker in Shika Light, Shika Dark, a derived theme, and glass. Confirm Settings and Adjust background remain undimmed, pointer menus/toasts/update notices add no scrim, and Quit over another dialog does not stack scrims. Check unchanged focus, outside-click behavior, and confirmation key guards.

## 0.11.2 release validation, 2026-10-27

- PASS: formatting, strict workspace/all-targets Clippy, bundled dependency notices, and parallel workspace tests: 756 passed, one existing ignored, and the documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` excluded.
- PASS: `scripts/release-app.sh` built 0.11.2 (build 13) with `com.hieule.shika` and Sparkle, signed, notarized, and stapled the DMG. Gatekeeper accepted it as Notarized Developer ID; strict nested signature verification passed. No bundled file contains the release Mac's home or checkout path.
- PASS: `scripts/appcast.sh` signed and verified the feed above published build 12. Feed version, enclosure URL, EdDSA signature presence, and final DMG length match the release.
- Packaging validation does not establish installed-app update/relaunch or the remaining native acceptance checks below. No normal app data or authenticated agent session was used.

## Quit guard and explicit recovery, 2026-10-26

Automated disposable-Git/fake-PTY regressions cover dirty/staged files, commits, base and manual-title preservation, setup bypass even with invalid current config, exact saved-id resume across repeated reopen/quit, missing-history and legacy fresh fallback, failed-spawn rollback, unsafe/missing/redirected/symlink Git roots, verified external renames versus real branch switches, concurrent single ownership, and failed-Switch recovery-hint rollback. Provider fixtures exercise cwd/epoch matching, no transcript parsing, Codex subagent/archive exclusion, and exact resume arguments for all four CLIs. CLI flags were rechecked against installed `--help`. The unfiltered workspace run hit the existing machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` assertion (Claude now resolves to `/opt/homebrew/bin/claude`); the remaining workspace tests pass when that single test is skipped. Formatting, strict Clippy, a debug bundle and strict signature verification pass.

Native smoke used a unique ad hoc bundle with an unconditional launcher bound to disposable app data, HOME/provider roots, a synthetic login-shell PATH and fake Claude binary. Its PID was checked as frontmost before input. No real agent/account or normal app data was used. Frames stayed outside the repo.

- PASS (native): dark Leftovers displays Reopen beside Remove; Enter opens recovery without launching. Resume restores the task card/name/branch and starts the fake CLI with `--resume sample-conversation` in its original dirty worktree. The footer no longer counts it as a leftover.
- PASS (native): Cmd+Q from the recovery dialog and from the running task opens Quit; repeated Cmd+Q, bare Enter, and Cmd+Shift+Enter do not quit. Escape returns to recovery, or back to the task terminal. Exact Cmd+Enter quits and retains the worktree/file and small recovery metadata. A subsequent launch has no live sessions until explicit Reopen. (Recorded before 2026-11-12; Quit now confirms with `y` and declines with `n`, so recheck.)
- PASS (native): deleting the synthetic provider history offers Start fresh, not Resume; confirmation launches the fake CLI without `--resume` and retains the same worktree and name. Inspected Quit and recovery in Shika Dark, Shika Light, and derived Dracula. The native window close button opens Quit instead of closing.
- [ ] Native menu Quit via pointer, busy-operation refusal, 300ms in-flight chord stress, unsaved text/IME in a prior editor, setup cancellation and failed-checkpoint recovery. AX menu selection did not establish native menu action dispatch in this smoke; the Command shortcut and window close were observed.
- [ ] Real authenticated conversation recall and private-format drift for Claude, Codex, Cursor CLI and Pi; unavailable/disabled CLI choice; refused-resume Start fresh… through Switch agent; many leftovers/agents, narrow windows, glass and Reduce transparency. Fake PTYs and fixture metadata do not establish these checks.

## Keyboard safety, 2026-10-25

Implemented with unit tests for the chord matcher, the 300ms grace window, the typing gate, which selections take typing, and the header target. None of the GUI behavior below has been exercised by hand; nothing here is checked. Use a built `.app` with `open -n`, an isolated `--data-dir`, and a disposable repo with a bare remote. Confirm Shika's window is frontmost before synthetic keys.

- [ ] A click on the empty column, the title bar, a footer gap, and a project header's blank area, with an agent terminal focused, leaves the terminal focused; the next keystroke is typed into the CLI.
- [ ] A click on a project header with a terminal shown changes neither the screen nor the focus. Cmd+N, Cmd+L, and Cmd+Shift+B then aim at that project (the picker says "in {project}"), the header is drawn selected, and the target is gone after any selection change, so `Ctrl+Q`, `j`, `k` back to the same card does not bring it back. The Lead chat header keeps naming the project of the card on screen, not the clicked one. With a project header already selected, or a resting Lead shown, the same click selects the header and the cards take focus.
- [ ] With the terminal focused, focus lands on the shown terminal (or Lead chat input) after: a successful Close, a Lead Stop, a Forget, an exited Lead resting, a cancelled-setup card removed, a launch-error card closed, Add project completing (cards, since a header shows nothing typeable), and a dialog dismissed with no saved focus. Typing right after each goes to the CLI, not to the list. With the cards (Ctrl+Q) or the Changes panel focused instead, each of these leaves focus there. A Lead-requested Close still returns to the Lead, and a Close the author opens on a worker while the Lead's `shika close` is still waiting for them to stop typing keeps the ordinary Close behavior (cancel leaves that worker's shown tab and returns there); the Lead's request is then refused once. Setup finishing does not take focus from the Changes panel.
- [ ] New focuses the new card's terminal at once. Typing during copy and setup is dropped and `j` does not move the selection. After Ctrl+Q during setup, finishing does not take focus back.
- [ ] Cmd+O opens the folder picker from the cards and from a terminal, and the Agent menu lists "Add project…" first with the key. Cmd+Shift+B opens Base branch for the header target, else the selection, else the first project, and "Base branch…" follows "Switch agent…". Neither shortcut is offered in Settings > Keyboard. Tooltips read "Add project ⌘O" and "Base branch ⌘⇧B". Plain `a`, `b`, and `r` on the cards do nothing.
- [ ] Yes/No dialogs (2026-11-12; the Command-chord checks that stood here are superseded and were not carried over as passed). In a real window, plain `y` confirms and plain `n` declines in each confirmation, in either case, and no terminal receives them. Close with Push offered ("Push and close"): `y` pushes, `d` discards, `n` cancels. Close with no Push ("Close"): `y` discards, `d` does nothing. Branch-switch Close, checkout "Stop the agent?", Remove project, Remove leftover worktree, and Reopen: `y` confirms, `n` returns, bare Enter does nothing; Reopen `f` starts fresh only when a conversation can resume. Stop the Lead: `y` stops, `f` opens "Forget the Lead?" (never deletes by itself), `y` there forgets, bare Enter does nothing. Resting Lead menu: Enter or a click opens the Forget question. Command, Control, Option, or Shift added to `y` or `n` does nothing. Key caps read Y and N (and D, F where offered), with no esc cap. Escape cancels each.
- [ ] Grace: hold or repeat `y`, `n`, `d`, `f`, and Enter while each dialog (Close, branch-switch Close, Stop, Forget step, resting menu, Remove project, Remove leftover, Reopen, Quit, worktree setup approval, a Lead question) appears; nothing is chosen in the first 300ms, Escape works at once, and a click works at once. Stop to the Forget step and the next question each start a new window.
- [ ] A Lead's `shika close` and a Lead chat question, requested while the author types in an agent terminal, a shell tab, and the Lead chat input, do not open until 3 seconds after the last keystroke, select nothing meanwhile, and never receive the typed keys. With another dialog open the request waits; `shika close` is refused after 120 seconds with "The author kept typing or had another dialog open. Try again later." A second Lead request meanwhile is refused as pending. A question under typing stays in the inbox and opens afterwards.
- [ ] Lead questions queue in arrival order: with one dialog open and two more arriving, they appear first come, first served. Settings > Keyboard accepts Cmd+D and Cmd+Enter now (they are no longer dialog chords); Cmd+Delete is still refused as text editing's.
- [ ] The creating card reads "↵ view setup" and "⌘⇧W cancel" with "setup is non-interactive" in the metadata row; a failed-setup card reads "↵ retry" and "⌘⇧W close" with "↵ retry setup" in the metadata row while the cards are focused; Enter on it retries, and a click on it lands on the cards, not a terminal. Check light and dark.

## Privacy audit and 0.11.0 packaging, 2026-10-24

- PASS: replaced the personal README screenshot with the existing disposable-project capture, labeled as simulated output and an earlier interface. Added repository ignore rules for local notes/worktrees, Claude local settings, and signing-key exports. Historical objects and old releases were deliberately left unchanged.
- PASS: Gitleaks 8.30.1 scanned all reachable Git patches after fetching origin/tags and a current tracked-file export. Its three historical alerts and one current alert are the same deliberately synthetic documentation token. Personal-path/email searches, commit identities, public screenshot pixels/metadata, and GitHub issue/PR titles/bodies were reviewed. No real credential was identified; this is not a guarantee about forks, caches, comments, attachments, or every historical image.
- PASS: formatting, strict workspace/all-targets Clippy, and bundled dependency notices. Final parallel workspace validation: 720 passed, one existing ignored, and the documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` excluded. The unfiltered run failed that existing assertion. An intermediate run during the full distribution rebuild also hit two usage-collector deadlines; both passed in the final parallel run after the build finished.
- PASS: six isolated shell-prefix checks cover distribution remapping with spaces in paths, whitespace/globs in caller flags, encoded flags and precedence, and unchanged local release/debug flags. Shell syntax and Git whitespace checks pass.
- PASS: `scripts/release-app.sh` built 0.11.0 (build 11), kept `com.hieule.shika`, embedded Sparkle, signed, notarized, and stapled the DMG; Gatekeeper accepted it as Notarized Developer ID. Strict nested signature verification passed. The executable and all bundled files contain neither the release Mac's home nor checkout path; dependency source locations use generic remapped paths.
- PASS: `scripts/appcast.sh` signed and verified the feed against published build 10. The enclosure points to v0.11.0, matches the final DMG size, and carries its EdDSA signature. This checks packaging, not an installed-app update/relaunch.
- Native acceptance for background images, title-bar alignment, CLI marks, full-app project reordering, and updater restart remains open below. No normal app data or authenticated provider session was used for this release validation.

## Centered title bar and background image, 2026-10-24

Title bar: terminal tabs are 42 high on the bottom line with their label lifted 4, so tab labels, `+`, Close task, the Changes toggle, and the Changes title row sit on the bar's middle line (y 24) with the traffic lights and wordmark. Background image: Settings > Appearance > Background image and Image effect, the Adjust dialog, and the backdrop behind glass; see `docs/background-image.md`.

Automated: 262 app tests pass, including framing cover/pan/zoom-around-pointer math, effect raster size and BGRA order, shared Dither/None rasters, and refusal of undecodable bytes; core tests cover managed names (no path escapes), fresh copies, pruning, lenient `background` loading, and framing/effect ranges. Formatting and strict workspace Clippy pass. Workspace tests pass except the machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`. `Cargo.lock` gains no crate: `image` uses the version and a subset of the formats GPUI already enables.

Not yet seen natively: the agent shell that built this could not capture the screen (no Screen Recording permission), so every check below is open.

- [ ] Header in Shika Dark, Shika Light, a derived theme, and glass: tab labels, `+`, Close task, the Changes toggle (header, empty-state strip, and open panel title) share the traffic lights' middle line; the active tab's outline and flares still meet the bottom line; hover shapes still fit beside the active tab; the column-hidden header keeps the wordmark aligned.
- [ ] Choose a PNG, a JPEG, and a large photo: each shows behind the column at 70% when opacity was 100%, crossfades in, and survives a relaunch. Moving or deleting the original changes nothing. A text file renamed `.png` shows the unreadable message and leaves the current image.
- [ ] Apply to: Sidebar shows the image only behind the column; Sidebar and terminal shows it behind both, same crop, still while the column resizes or hides and the Changes panel opens.
- [ ] Each effect in light and dark; ASCII, Halftone, and Scanlines switch paper with the theme side; blur steps soften the image; opacity 100% and Reduce transparency paint solid; removing the image returns to desktop glass with the blur radius.
- [ ] Adjust: drag pans and stops at the edges, scroll and pinch zoom around the pointer, the track and `-`/`+` zoom, arrows and `h j k l` pan, `0` resets, Apply saves and returns to the image row, Cancel and Escape drop the draft, focus returns to where Settings opened.
- [ ] `backgrounds/` keeps only the current copy after Replace and Remove; Settings shows "Image unavailable" with Replace and Remove after the copy is deleted.

## Sticky project promotion

Supersedes the last-card demotion behavior below. A project that has shown its own card stays promoted for this app run, even after its last card closes. Promotions reset on relaunch; saved project, picker, Settings, and Lead order stay unchanged. Existing promotion motion and card exits are unchanged.

Automated: `cargo test -p shika` passes all 284 app tests. Regression coverage includes closing every card, reopening a promoted project, promoting another project, removed/added projects, relaunch reset, and Lead/worker placement. Workspace validation passes 785 tests with one existing ignored when skipping the already-documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`; the unfiltered run fails that test (`claude` resolves to `/opt/homebrew/bin/claude`). Formatting, strict workspace Clippy, and `./scripts/bundle-app.sh --debug` pass. The bundle was built, not launched; native acceptance remains pending.

- [ ] In the full app with disposable repositories: promote a bottom project, close its last card, and confirm only the card's exit/collapse plays while the project keeps its place. Repeat with Reduce Motion, multiple projects, failed/cancelled starts, and reopening a task.
- [ ] Confirm navigation follows the displayed order, new first-card promotions still slide, stopping a Lead promotes returned workers' projects, and relaunch restores the saved project order without starting agents.

## Occupied-first projects, 2026-10-24 (historical behavior)

Projects with cards shown in Projects precede empty headers, retaining saved repository order within each tier. Last-card exits finish before demotion. Groups slide together over 220ms on the existing curve; Reduce Motion is instant. Leads, picker order, Settings order, selection, and saved projects are unchanged.

Automated: 255 app tests pass, including occupied/empty ordering, Lead/worker placement, deferred demotion, animation endpoints, interrupted retargeting, and reduced motion. Formatting and strict workspace Clippy pass. Workspace validation passes 708 tests with one existing ignored after excluding the already-documented machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`; the unfiltered run still fails that test.

- PASS (limited native measurements): a temporary fixture using the production `project_motion` wrapper, opened with `open -n -W` as an ad hoc signed app with a unique fixture bundle ID, never opened Core or any app data. The last project moved monotonically from y=282 to y=194 while both empty headers moved down; header/group heights stayed fixed. Scrolling changed screen coordinates without starting another transition. Reversing the reorder after 70ms retargeted without returning to the original start and settled at y=194. The fixture and its logging are not shipped. This checks native wrapper layout, not complete task lifecycle or perceived smoothness.
- [ ] In the full app with disposable repositories: start a first agent under an empty bottom project. Its header/cards slide above the empty projects; `j`/`k`, Cmd+]/Cmd+[, and numbered agent shortcuts follow the displayed order. Focus and the live terminal stay intact.
- Superseded: last-card demotion is no longer intended. Use the sticky project promotion checks above.
- [ ] With a tall scrolled sidebar, new selection reveals its final position; manual scrolling and ordinary status redraws do not replay motion. Click moving headers/cards and confirm hitboxes track their visible positions.
- [ ] Check full-app perceived smoothness in Shika Light, Shika Dark, a derived theme, and glass. Reduce Motion skips translation, including when enabled mid-animation; no terminal resize occurs. Native palette/focus/lifecycle acceptance remains pending.

## Local bundle ID, 2026-10-24

`scripts/bundle-app.sh` bundles are `com.hieule.shika.dev`; `release-app.sh` passes `--distribution` and keeps `com.hieule.shika`. Notifications start for any bundle ID. Formatting, strict Clippy, and workspace tests pass (249 app, 386 core, 67 terminal; one existing ignored) except the machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`.

- PASS: `./scripts/bundle-app.sh --debug` gives `CFBundleIdentifier` and `codesign -dv` `Identifier` `com.hieule.shika.dev`, ad hoc, satisfying its designated requirement; `assets/macos/Info.plist` is unchanged. `./scripts/bundle-app.sh --distribution` (the release profile, as `release-app.sh` calls it) gives `com.hieule.shika` in both. An unknown argument exits 2 with usage.
- PASS: The dev bundle opened with `open -n ... --args --data-dir <disposable> --diagnostics-file <file>` wrote `notification_center_initialized=true`, and usernoted logged "Sending request for permission for com.hieule.shika.dev" and presented the permission alert. Status stayed denied (1) because nobody answered it, so no banner was posted.

- [ ] A dev bundle opened with `open -n target/debug/Shika.app --args --data-dir /absolute/disposable/dir` asks for notification permission once as its own entry, then posts a banner when a card turns Ready; a click on it selects that card.
- [ ] After the one-time cleanup (remove Shika from System Settings > Privacy & Security > Screen Recording, add `/Applications/Shika.app`, restart Shika), `screencapture` from an agent shell in the release produces an image, and keeps working after a dev bundle is rebuilt, launched, and given Screen Recording.
- [ ] The release keeps its notification permission after a dev bundle is approved, and vice versa.
- [ ] A notarized `release-app.sh` build reports `com.hieule.shika` in `Info.plist` and `codesign -dv`, and Sparkle offers it as an update to an installed release.

## CLI marks on cards, 2026-10-24

Line two shows each CLI's mark (`crates/shika/src/agent_marks.rs`) in place of its name. `cargo test -p shika agent_marks` and Clippy pass; the debug bundle builds with the Lobe Icons and Pi notices.

- [ ] Resting Leads for Claude Code, Codex, Cursor CLI, and Pi (seeded `lead` records in an isolated `projects.json`) show the matching 14px mark, then `·` and "Lead"; hovering the mark shows the CLI name.
- [ ] A live draft card shows only the mark on line two; after naming, mark · branch · diff stat line up on one baseline, and the branch still truncates first.
- [ ] Marks follow the line's ink: ink-4 at rest, ink-3 on the selected card, in Shika Light, Shika Dark, a derived theme, and glass.
- [ ] Switch agent changes the mark with the CLI. A click on the mark selects the card and focuses its terminal like any card click.

## Manual task names

See [docs/task-names.md](docs/task-names.md) for the public FAQ and contributor contract. Workspace tests passed (375 passed, one existing ignored); formatting, strict Clippy, and dependency-notice regeneration passed.

A scratch copy outside the repository, built as an ad hoc signed `.app` with GPUI/platform `test-support`, used an isolated data directory, a disposable repository, and fake Pi binaries (no provider/model calls). Events were injected through GPUI, not macOS Accessibility; text-composition ranges were exercised through `EntityInputHandler`. Production code contains no test hook. A repeated scratch-bundle launch also spawned a second instance without isolation arguments and added only temporary project/journal entries to normal app metadata; those exact entries were removed, preserving real entries and worktrees. The final successful run used a unique bundle identifier and hard-coded disposable Core data in the scratch harness. Do not rely only on launch arguments for a destructive test hook.

- PASS (injected): right-click an unselected live card, then click Rename task or press Enter, opened that card's preselected full name without changing selection. Escape restored the original terminal focus. Cmd+Shift+R opened Rename for the selected card.
- PASS (injected): Cmd+N and Cmd+Shift+W did nothing during editing. Blank names were refused; Cmd+V pasted a Unicode/emoji name, and Enter trimmed/applied it to both the card and core session without a CLI submission or journal change. Native marked-text replacement/selection used the correct relative UTF-16 range.
- PASS (injected): a notification click during Rename changed selection but kept the editor focused; applying still renamed the original target and restored the newly selected, visible terminal rather than the hidden opener.
- PASS (frames): menu and Rename dialog in Shika Light, Shika Dark, Catppuccin Frappé, and 60% sidebar opacity, including solid popup, selected name, field outline, and existing dialog tokens.
- [ ] Real mouse/key macOS translation, Agent-menu dispatch, and a real input-method candidate window; Enter/Escape during composition must not submit/cancel the dialog.
- [ ] Mouse caret placement and drag selection, long-name horizontal scrolling, Option word navigation, copy/cut, combining marks, and validation over 80 characters in the GUI (grapheme/range/validation arithmetic is unit tested).
- [ ] Ready/Working/Asking tasks: renaming leaves elapsed time, activity, seen state, PTYs, and unsent drafts alone; future activity and failed-check notifications and Close show the new name.
- [ ] Rename before the first prompt and while CLI-title discovery is in flight: display name stays manual while automatic branch naming proceeds independently. Published branches, switched HEAD, and Close safety remain unchanged (core behavior is covered by tests).
- [ ] Future Create PR previews prefill the new name; existing commits/PRs are unchanged. Preview/publish defaults and historical commit preservation are covered with real Git and fake gh.
- [ ] Setup-running/failed Rename is disabled; disappearing target or lost opening focus falls back safely. Relaunch auto-restores no live sessions; explicit Reopen preserves the name checkpointed at confirmed quit.

## Card exit rendering repair, 2026-10-13

Workspace tests passed (547 passed, one existing ignored), as did formatting, strict Clippy, `cargo build -p shika`, `./scripts/bundle-app.sh --debug`, and strict bundle signature verification. A unit test covers a row that retains its gap during shrink, collapses monotonically, and ends at exactly zero height and padding.

The stock debug bundle was opened with a disposable `--data-dir` and disposable alpha/beta repositories. A separate scratch bundle outside the repository used a unique bundle id, hard-coded disposable Core data, fake Pi processes, actual worktrees, and a local bare remote. Its native GPU frames and measured row bounds exercised the production card renderer. GPU readback takes longer than the exit, so the exit clock was expanded tenfold only in the scratch copy for intermediate image inspection, then restored to the production 160ms shrink and 220ms collapse for a second matrix of layout samples. No fixture or timing change ships in the app.

- PASS (reproduction): the old negative exit margin reduced a 237px project group to 22px during collapse, squeezed a surviving card to zero height, and jumped the next project header. Removing that margin alone stopped the group collapse but left the extra gap to jump on removal. The repaired row owns and collapses its leading gap.
- PASS (native frames and production-time bounds): first, middle, last, only-card, and second-project closes affect only the departing face and its row. Every surviving face remains 65px high and full width. Rows above stay put; following cards and project headers move by exactly the departing 71px slot. Final removal causes no extra movement. Title-bar pixels stay identical across captured exit frames. Shika Light, Shika Dark, and Catppuccin Frappé were inspected.
- PASS (native key): after raising and confirming the isolated Shika window, a synthetic Cmd+Shift+W closed the first card. Its exit frames, replacement selection, and card focus matched the direct close flow.
- PASS (flow invocation): the scratch fixture invoked the card context menu's existing Close handler and the real Close dialog's Discard/Push handlers. Dirty work was discarded; an unpublished commit was pushed to the disposable bare remote. These paths produced the same exit. This verifies rendering and handler integration, not native mouse translation for those controls.
- PASS (socket): a real `shika close` client closed a worker owned by a real detached Lead session, returned `closed`, and restored selection and terminal focus to the Lead. Ordinary close paths restored card focus as before.
- PASS (scroll): closing an offscreen first card in a tall column retained the manually set -260px offset through shrink, collapse, and final removal, with the remaining cards still painted.
- [ ] A Lead's `shika close` on a worker far from the Lead in a tall column scrolls the Lead back into view when focus returns to it. Fixed after the native pass above, not yet checked by hand.
- [ ] Real-provider, normal-speed perceived smoothness, rapid repeated closes, glass, and Reduce Motion still need hands-on checks. The older progress/failure/terminal-grid checks below remain separate from this rendering repair.

## Close animation, 2026-10-09

Workspace tests, formatting, and Clippy passed; the easing curve and exit timing are unit tested in `model.rs`. A browser prototype was used to choose the motion and was not committed. The GUI checks below are open.

- [ ] Cmd+Shift+W on a clean idle task: the card dims and reads "Closing...", the terminal fades behind the wave and "Closing...", and no `[process exited]` line reads as the result; then the card shrinks, fades, and collapses while the cards below slide up and the next terminal appears.
- [ ] Discard and Push from the Close dialog show the same closing state while the dialog reads "Working...", including a slow push.
- [ ] A failed close (a failed push, or a tree that turns dirty) restores the card and terminal and shows the error toast.
- [ ] Closing the last card of a project leaves the header alone after the exit; closing a Lead and a Lead-started worker (`shika close`) look the same.
- [ ] macOS Reduce Motion: the card and terminal dim without fading, and the card leaves without the exit.
- [ ] The terminal's grid size does not change during the fade (no SIGWINCH redraw), in light, dark, and translucent themes.

## Card context menu

See [docs/keyboard-flow.md](docs/keyboard-flow.md#card-context-menu). Use disposable repositories and an isolated `--data-dir`.

Initial Close-only menu validation (before Rename task was added): workspace tests passed (369 passed, one existing ignored), formatting and strict Clippy passed. A scratch copy outside the repository, built as an ad hoc signed `.app` with GPUI/platform `test-support` and an isolated data directory, injected events through `Window::dispatch_event` / `dispatch_keystroke` and captured `render_to_image` frames. The two cards were synthetic setup-failed cards: no worktrees or live PTYs were created. The production source has no test hook.

- PASS (injected): right-click and Control-click the unselected card opened Close task without changing selection. Escape and an outside click dismissed and restored the previously selected terminal's focus. The outside click did not activate the underlying header control.
- PASS (injected): plain `j` and Cmd+N neither changed selection nor opened another overlay; no input was queued to the previously focused terminal. Click, Enter, and Cmd+Shift+W removed only the clicked failed card, keeping the other card.
- PASS (frames): light, dark, Catppuccin Frappé, and 60% sidebar opacity showed a solid, readable menu using the existing overlay and key-cap colors.

The remaining checks below require real macOS input and/or live tasks; injected events do not establish native event translation or Git safety dialogs.

- [ ] Right-click and Control-click a selected or unselected card, including its branch, diff stat, and PR mark: Close task `⌘⇧W` appears at the pointer, with no selection change or terminal input.
- [ ] Click Close task, Enter, and Cmd+Shift+W target the clicked card, even when another card was selected; clean idle tasks close, dirty/unpushed/active tasks use the existing confirmation, and branch-switch recovery remains unchanged.
- [ ] Escape and outside clicks dismiss, restore terminal/cards/Changes focus, preserve selection and unsent drafts, and never activate an underlying control or type into a PTY. Other app shortcuts do nothing while the menu is open.
- [ ] Setup-running cards cancel through Close; failed cards are removed; asynchronous cleanup cannot make the menu close a different card.
- [ ] Menu fits near window edges and over a scrolled column; light, dark, a derived theme, and translucent backgrounds keep the popup solid and readable, with the existing hover wash.
- [ ] Left-click selection, card keys, terminal input, the Close task button, and Agent menu remain unchanged.

## Changes panel

Designed 2026-10-08; see [docs/changes-panel.md](docs/changes-panel.md). Use a built `.app`, an isolated `--data-dir`, and a disposable repository with a local bare remote.

### File cards, 2026-10-10

Automated validation after integrating current main: 455 workspace tests passed (one existing ignored test), formatting, strict Clippy, debug bundle build, and strict signature verification passed. The native captures below predate that main merge. New tests cover card row ordering/bottoms for binary/capped/mode-only files, range-based folding, visible file/cap navigation, fold scroll anchoring, stable path/status identity on refresh, safe filename/directory/rename labels, and a 50,000-line index. Header inks meet 4.5:1 on the opaque header wash across the complete catalog and the existing synthetic themes/glass/Reduce transparency matrix.

A scratch copy outside the repository, with GPUI test-support, hard-coded disposable Core data and a unique bundle id, rendered synthetic diffs without PTYs or Git reads. These are injected/native-render checks, not macOS input or provider acceptance:

- PASS (injected): filename and directory header clicks fold/unfold; panel focus stays in place. Applying a same-task result preserves the current fold. `l`/`h` move code, `]` moves to a visible file header, and `g` returns to the top.
- PASS (frames): quiet file outlines, two-row filename/counts and directory/status hierarchy, rename paths, binary/cap/mode-only rows, no hunk metadata or added/removed signs, and pinned number gutters in Shika Light, Shika Dark, Rosé Pine, 60% terminal glass, 320px width, and terminal fonts 8/32. Sampled 60% glass pixels: header/tints alpha 255, context/body/bottom/gutters alpha 153, with no second card fill.
- PASS (index benchmark): identical 25-file / 50,000-line synthetic diffs, 15 debug runs per version on Apple silicon: median full-index build 14.30ms before, 14.42ms after. A separate range-fold check took about 20µs and produced 50 spans, not 50,000 elements. The native 50,000-line list was scrolled and captured at several positions, but capture time includes GPU readback and is not frame-rate evidence.
- [ ] Real mouse/trackpad input, momentum, scrolling frame times alongside a streaming CLI, and the inherited refresh/focus/Close checks below on the new presentation.
- [ ] Click/fold while a Git refresh or cap expansion is actually in flight; changing cards/closing clears folds, with no stale fold applied to another task.
- [ ] At the bottom of large files, outlines/corners and pinned gutters stay correct under rapid scroll, resize, and repeated folds; caps still expand by click/`o`, and folded cap rows are skipped.

### Original presentation, 2026-10-08 (historical evidence)

The signs, status letters, full-path headers, and hunk labels in the original frame checks below have been replaced by file cards. Those older visual checks do not validate the new presentation.

Exercised 2026-10-08 on a debug bundle with a disposable repository, a local bare remote, and an isolated `--data-dir`, with real Claude Code tasks that were never sent a prompt (they sat at the folder trust prompt, so no card turned Ready). The session had no Accessibility or Screen Recording permission, so input and screenshots came from a scratch copy of the app built outside the repository with GPUI's `test-support` feature: a hook fed keystrokes, clicks, drags, scroll wheel events, and window resizes through `Window::dispatch_keystroke` and `Window::dispatch_event` (the app's real keybindings, key contexts, focus, and hit testing, but not macOS's own event translation), and saved frames with `Window::render_to_image`. The worktree's code is unchanged by that hook. The change set had a commit with a rename plus edit, uncommitted edits, a CRLF file, a mode change, a 3,000-line rewrite, 20 committed and 10 untracked 1,800-line files (past the total cap), an untracked binary, and an untracked file with a 20,000-character line, tabs, escape and bell characters, a mid-line `\r`, CJK, emoji, and a bidi override.

- PASS (injected): Cmd+Option+B opens the panel focused from the cards and from a terminal, and closes it from the panel and from the cards. Pressed while the terminal has focus and the panel is open, it closes the panel and focus stays in the terminal. Escape from the panel restored the cards, or the agent terminal, whichever opened it. Clicking the toggle button in the terminal header and in the panel's title row opens and closes it, at the same place; the closed-state tooltip reads "Show changes ⌥⌘B" and the button sits 8 after Close task.
- PASS (injected): Ctrl+Q from the panel returns to the cards with the panel open. Clicking the terminal focuses it and leaves the panel open. Cmd+T from the panel opens a shell focused; `j j j G Escape` typed there reached the shell and left the panel pixel-identical. Cmd+] / Cmd+[ from the panel changed the agent, kept focus in the panel, and the panel followed: the second task showed "No changes", the first its diff from the top. Cmd+Option+B did nothing while the picker was open, and cancelling the picker returned focus to the panel.
- PASS (injected): `j`, `]`, `[`, `G`, `l`, `h`, `o`, and `r` act as specified; `l`/`h` and a sideways wheel move only the line text while the gutter and headers stay put, with sub-cell offsets from the wheel; the vertical wheel scrolls; a click on a collapsed row expands it. `d`/`u`, Space/Shift+Space, `g`, `k`, and the arrows were not sent individually; their arithmetic is unit tested (`keys_scroll_by_rows_pages_and_files`).
- PASS (injected): Dragging the left edge resized the panel live, stopped at 320 and where the terminal would go under 420 (640 at a 1600px window), never closed it, and saved `changes.width` once on release. A double-click on the edge restored and saved 480. With the panel open, the column's own drag stopped at 700, leaving the terminal 420.
- PASS (injected): Window resizes gave column/panel widths of 540/480 at 1600, 540/440 at 1400, 540/340 at 1300, 360/320 at 1100, and 320/320 at 960 (terminal 320). Cmd+B at 960 gave the panel its saved 480. Growing back restored the saved widths. At 320 the title row dropped its hints.
- PASS (frames): Rows, gutter, signs, rename `old → new` with a dim arrow, M/A/R/U letters, counts, hunk headers, "Binary file", "Large diff hidden - 6,000 lines", the total cap collapsing every later file, control pictures for escape, bell, and the mid-line `\r`, `�` for the bidi override, CJK and emoji, and a CRLF line without a visible `\r`. Sampled pixels: Shika Light solid added tint `#E3E8DE`, removed `#ECE4DE` on `#F1F2EC`; light glass `#E7EEE3` / `#F1EAE3`; dark solid `#252D24` / `#2E2521`; dark glass `#242C23` / `#2C231F`, all opaque. With frost on the terminal at 60%, the panel's list had the terminal's alpha (153) and the title row the header's (128): no double fill. Catppuccin Frappé repainted the panel live with derived colors.
- PASS (frames): "No agent selected", "No changes" on a fresh task, and "Could not read changes" with `fatal: not a git repository: /nonexistent/dir` when the worktree's `.git` file pointed nowhere; `r` recovered once it was restored.
- PASS (diagnostics file): opening on the 48,733-row result read and parsed in 60 to 73ms and indexed in 14ms (debug build, background executor). `r` after an edit read again and the title stat changed from +57011 to +57012. Reopening read once; nothing ran in 5 seconds closed. Relaunch started closed, and the leftovers dialog blocked the toggle.
- [ ] The same checks with real keystrokes, clicks, and trackpad gestures (macOS event translation for ⌥⌘B, momentum scrolling), and the View menu item.
- [ ] Clicking a Ready card, including its diff stat, selects that card and focuses its terminal. The panel stays closed. The stat has no pointer, hover color, or tooltip. (No card turned Ready: no prompt was sent.)
- [ ] The panel refreshes when the shown card turns Ready, keeping scroll on the same card, and does not refresh on its own while the agent works. (Same reason.)
- [ ] Escape after the saved shell tab was closed falls back to the cards.
- [ ] Frame rate while scrolling the 48,733-row result and while an agent streams output beside it; frames were not timed.
- [ ] "Preparing worktree" during configured setup, "Setup failed", and "Reading changes" after 500ms on a slow read.
- [ ] Deleted, mode-only, untracked symlink, and no-trailing-newline rows (in the set, not inspected), an untracked file over 1 MiB, and an expand past the 100,000-line limit.
- [ ] Gruvbox and the light derived themes; translucency at 85%; Reduce transparency.
- [ ] Cmd+Option+B does nothing while Settings, Base branch, Close, or Create PR is open; the toast stays over the terminal. A click on a card, including its diff stat, also leaves the panel closed while an overlay is open.
- [ ] While the panel is open, `git status`, commits, and pushes in a shell never hit `index.lock` errors.
- [ ] Added after the run above, covered by unit and disposable-repository tests only: with a task worktree's `.git` file deleted, the panel shows "Could not read changes" with `not a git repository` and the card hides its diff stat; `git worktree repair` and `r` bring the diff back.
- [ ] Collapsed rows name their cap: "Large diff hidden - N lines" over 2,000 changed lines, "Large file hidden - 1.1 MB" for an untracked file over 1 MiB, and "Diff hidden - N lines" on small files past the total budget; each expands on click and `o`.
- [ ] CJK and emoji lines: wide characters take two cells, `l`/`h` and a sideways wheel never show half a glyph at the left edge (a blank cell instead), and the gutter and later columns stay aligned; combining accents stay on their letter.

## Software updates, 2026-10-08

Exercised with the local recipe in `docs/updates.md`: bundle id `com.hieule.shika.updatetest`, a disposable `--data-dir`, and a feed served from 127.0.0.1. The test state was removed afterwards.

- PASS: `scripts/release-app.sh` built build 101 with Sparkle embedded; notarization accepted it, and it was stapled and passed Gatekeeper.
- PASS: `scripts/appcast.sh` wrote and signed the feed, and `sign_update --verify` accepted it. A second run against the published build 101 refused build 100.
- PASS: A Developer ID signed build 100 with automatic updates loaded Sparkle under the hardened runtime, fetched the signed feed, and downloaded and verified the DMG. On quit it was replaced in place by build 101, which `spctl` accepted as Notarized Developer ID.
- PASS: The release bundle's Shika menu lists "Check for updates..." first. The second launch showed Sparkle's "Check for updates automatically?" prompt. The menu item fetched the feed and reported "You're up to date!"
- [ ] Install and Relaunch from the update window, on a real release: Shika quits, updates, and reopens with projects intact.
- [ ] The update window renders the Markdown release notes legibly in light and dark.
- [ ] `cargo run` and a `bundle-app.sh` bundle show no "Check for updates..." item.
- [ ] The first real release after 0.3.0 reaches an installed 0.3.0 through `https://useshika.com/appcast.xml`.

The standard Sparkle windows are no longer shown. The corner card still needs a release-build pass:

- [ ] Second launch shows "Check for updates automatically?" in the terminal's bottom-right, in Shika's dialog colors, in light and dark. Check automatically and Not now both dismiss it. No Sparkle sheet appears.
- [ ] Check for updates shows "Checking for updates..." and then the toast "No newer version found." when the feed has nothing newer.
- [ ] A newer feed shows "Shika {version} is available" in the terminal's bottom-right, with Ignore and Download. Ignore dismisses it. Download shows progress there, then "Restart to update" centered in the window, with Later and Restart. Clicks outside that card still reach the app.
- [ ] Restart quits, replaces the app, and reopens with projects intact. Later dismisses the card and installs on the next quit. Check for updates brings the restart card back before that quit.
- [ ] The card does not take focus: typing and Escape still go to the terminal. A dialog covers it until the dialog closes.

## Themes, 2026-10-07

Automated validation: workspace tests, formatting, and strict Clippy passed, and a debug bundle was built. Tests cover `theme` defaults, unknown and wrong-side ids, mode stepping, a byte-identical Shika chrome and palette snapshot across solid, glass, and Reduce transparency, and, for every catalog theme plus synthetic dark, light, and low-contrast themes, 4.5:1 secondary and status text on the column, the active tab matching the terminal, the shared column background, and solid popups. The bundle was opened with a disposable `--data-dir` and a forced mode opposite macOS's; it started and was quit. No screenshots or input were taken, so nothing below is established.

- [ ] Theme Light and Dark force the window, traffic lights, menus, and tooltips whatever macOS says; System follows a live macOS appearance change again, in both directions.
- [ ] `h` / `l` on Light theme and Dark theme step and wrap through the catalog, repaint the chrome, and recolor every live agent and shell terminal at once. The choice survives a relaunch.
- [ ] Several derived themes (Catppuccin, Rosé Pine, Tokyo Night, Dracula, Gruvbox) look like themselves: cards, selected card, dialogs, key caps, segmented tracks, toast, status dots, and timers, opaque and in glass, with frost on the sidebar alone and on the terminal.
- [ ] The Settings panel scrolls in a 600px-high window and `j` / `k` keep the selected row in view.

## Confirmed PR publishing

Automated validation: 285 workspace tests, formatting, strict Clippy, debug app bundle, and strict signature verification passed. Sixteen publishing tests use real disposable Git repos/worktrees, fake gh, and a local bare push transport. They cover recorded main/dev mapping, explicit missing-target selection, origin mapping, preview preserving the real index, ignored files, stale previews, commit/push/target arguments, existing PR reuse excluding same-named fork branches, partial-failure retries without duplicate commits, hook failure preserving staged work, unfinished merge refusal, dirty-submodule detection, switched-source refusal, and bounded subprocess timeout. No real GitHub PR or normal app data was changed.

Remaining integrated checks (not established by unit/fixture tests):

- [ ] Built .app opened via `open -n ... --args --data-dir /disposable/data` discovers gh outside system PATH; missing gh/auth failures state the cause without staging work.
- [ ] Metadata Create PR, Agent menu, and Cmd+Shift+P work from cards and terminals; active/blocked agents, busy work, and overlays prevent conflicting entry. Cancel restores focus and unsent terminal drafts.
- [ ] Light/dark, opaque/glass, hidden column, and minimum-size window: title, description, and target fields, file-list scrolling, the empty "Nothing new to commit" line, branch-list selection, busy copy, and inline errors render legibly.
- [ ] Disposable GitHub repository: start from main and dev, change project base afterward, confirm PR still targets each task's original base; delete its base and verify explicit selection with no fallback.
- [ ] Review the diff and test manually, then publish edited/new/deleted files: normal hooks/identity/signing apply, title can be edited, a written description becomes the PR body, an empty description still uses the commit messages, GitHub URL opens, and task/PTYS remain alive. No merge happens.
- [ ] Network/auth/protected-branch rejection and PR failure retain work. Reopen and retry; no empty/duplicate commit or duplicate PR. Existing PR receives subsequent approved commits.
- [ ] Shell edits/commits/branch switches after preview refuse stale confirmation. Rebase/merge/conflicts refuse publishing. Close remains the existing non-committing safe-close flow.

## PR checks mark, 2026-10-08

Automated validation: workspace tests, formatting, and strict Clippy passed. Core tests cover PR number parsing, check classification (fail fast, pending, passed, cancelled and skipped as finished, commit statuses), one scoped `gh pr view` call against a fake gh, and `origin/<branch>` moving after a real push to a local bare remote. App tests cover the watch schedule: first read after 10 seconds, 30/60/300 second intervals, error backoff, no GitHub reads after a pass, slow reads while red, a push restarting the round, stale previous-head results, the empty-rollup grace, the six-hour cap, merged/closed PRs, and notifying once per change into red. No real GitHub PR was read or changed by the tests. See [PR checks on the card](docs/pr-checks.md).

Remaining integrated checks (not established by unit/fixture tests):

- [ ] Disposable GitHub repository with Actions: Create PR shows `#N` with the ring, then a check on success. A failing job turns the mark red with the cross and posts one "Checks failed" notification titled `{project} - {task}`; a click on it selects the card.
- [ ] Push a fix from the task shell, and separately from the agent: the mark returns to the ring within about 10 seconds and settles on the new commit's result. Re-running the failed job on GitHub without a push clears red within five minutes.
- [ ] A repository with no checks shows `#N` alone after about three minutes. Merging or closing the PR removes the mark. Offline or signed-out gh keeps the last mark and never shows a toast.
- [ ] Clicking the mark opens the PR and does not focus the terminal; the tooltip names the state. Mark renders legibly in light/dark, opaque/glass, and a narrow column, where the branch truncates before it.

## Agent activity and stable turn timer, 2026-10-07

Automated validation: 269 workspace tests after rebasing onto current main, formatting, strict Clippy, debug app bundle, and strict signature verification passed. Tests cover immutable turn epochs during typing/interactions/active Enter and Ready/Working flicker, once-per-turn notification budgets, blocked safe close, candidate/history submissions and native editor clearing, literal text questions, stale/quoted status chrome, content-based redraw/draft filtering, scrollback-independent live sampling without paint side effects, old lifecycle reads crossing submissions, same-sequence recovery, bridge bounds/order/cleanup, and optional launch failure.

The actual installed Pi loader loaded the temporary extension with no errors. A real Pi TUI in a disposable cwd and disposable Pi configuration emitted startup `{seq:1,state:"idle"}` while running, without submitting a prompt or making a model request. This verifies startup loading/reporting, not a full provider turn or GUI interaction. No normal app data or user/global CLI configuration was changed. See [agent activity](docs/agent-activity.md).

Remaining integrated checks (not established by fixture/unit tests):

- [ ] With each real CLI Working, type a draft, accidentally press a key, click other cards, focus/unfocus the window, scroll history, switch shell tabs, and resize. Timer retains the turn epoch; status does not falsely finish from interactions.
- [ ] Submit a new prompt, including Up/Enter history recall after completion. It gets a new timer and notification budget. Enter while Working or answering a blocker does not reset the current epoch.
- [ ] Long quiet tool/model work retains Working when live working chrome or a lifecycle report remains. A final ordinary text question can become Ready to check.
- [ ] Cursor CLI: while the braille status row is up, including after a reply that contains a `>` quote, the card stays Working and does not notify. The notification arrives only after that row clears.
- [ ] Actual permission/structured-question dialogs become Asking you and resume without resetting time. Cancellation, interruption, rejected requests, and process failure settle correctly.
- [ ] First blocker or completion notifies once; later completion still produces an unseen result and fresh diff stat. Notification click selects the task.
- [ ] Close protects active and blocked clean tasks; idle drafts do not create a false Working warning. Existing dirty/unpushed/branch-switch safety remains intact.
- [ ] Pi completes fast and continued/retried turns correctly with the temporary extension. Missing/unsupported reports fall back; multiple concurrent sessions do not cross-report.
- [ ] Asking amber dot, hints, ordering, and timer chrome render correctly in light/dark, opaque/glass, narrow/wide, and hidden column modes.

## Resizable and hideable agent column, 2026-10-06

Automated validation: workspace tests (including `column` settings defaults, clamping, and round trip), formatting, and Clippy passed. A debug build with disposable data was driven with synthetic mouse and key events while its own window was frontmost: dragging the edge saved the new width once the drag ended, the footer dropped its hints at 364px, double-click restored 540px, the icon buttons and Cmd+B (from a focused shell) hid and showed it, and the hidden header placed the button after the traffic lights. Card truncation at 320px was checked once. Light mode, full screen, and translucency were not checked.

- [ ] Drag the edge with a real mouse all the way to the window's left edge: the column stops at 320px and stays on screen. The resize cursor stays through the drag, the line shows on hover and while dragging, and a TUI (Claude Code, Codex) redraws cleanly at the new width without the card turning Working.
- [ ] Hidden column: Cmd+B, View menu, and both buttons toggle it from cards and from a terminal; Cmd+]/Cmd+[ and `j`/`k` change the agent on screen; dialogs and the picker still open centered.
- [ ] A small window clamps the column so the terminal keeps 420px; growing the window brings the saved width back. Quit and relaunch keeps width and hidden state.
- [ ] Light and dark, opaque and translucent, and full screen (button at the 18px inset with no traffic lights).

## Activity sampling with many open agents

The synthetic `benchmark_unchanged_agent_screens` compares the old unconditional text copy, detector, and signature pass with cached sampling on 12 unchanged 40-row, 120-column panes. Run `cargo test -p shika benchmark_unchanged_agent_screens -- --ignored --nocapture`. In one Apple silicon debug run, 500 passes took 2.51s rescanning versus 0.14ms reusing the samples. This measures just the inspection loop, not the full app tick, CPU while streaming, or key-to-display latency. Regression tests check title and resize invalidation, synchronized output, and that unchanged samples still allow idle confirmation and consume output watermarks.

- [ ] In optimized builds, compare idle CPU and occasional typing stalls with several open agents, then repeat with multiple panes streaming. Verify hidden agents still show status and notify on completion or a recognized blocker.

## Sidebar cost during terminal typing

A GPUI regression test with disposable app data and a terminal pane verifies that a terminal-only invalidation repaints the terminal without rebuilding the sidebar. Notifying Shika still rebuilds the sidebar. This tests redraw isolation, not macOS input-to-display latency.

- [ ] Compare optimized builds before and after with the same window geometry, project list, appearance, and CLI. Test echoed input at an idle prompt, then repeat during steady output. Toggle Cmd+B in each build and compare lag spikes, not just average CPU. Use a plain shell as a control for CLI-specific echo delay.
- [ ] With the sidebar visible, verify mouse hover and scrolling, selection reveal, resize, theme changes, Working pixels, and project promotion while the terminal is receiving output.

## Close after a branch switch, 2026-10-05

Automated validation: all 204 workspace tests passed, including rename-then-PR-checkout recovery, protection across Close/Discard/Push, and distinguishing detached HEAD from a genuine git failure. Formatting and diff checks passed. The reported live worktree was inspected read-only; its checkout was not changed.

- [ ] In an isolated app, rename a task branch, let the card refresh, and switch to an existing PR branch. Close names the current and task branches, without the misleading git-status prefix, in light and dark mode.
- [ ] Return to the renamed task branch in that card's shell and Close again. The task closes through the normal checks, and the separate PR branch remains.

## Task-scoped terminal tabs

Automated validation: 193 workspace tests, formatting, strict Clippy, debug app bundle, and strict signature verification passed. Coverage includes independent shell PTYs, refusing to close the agent or another task's shell, closing all remaining PTYs with the task, tab wrap navigation, selection after removal, and Command keys staying out of PTY input.

The debug bundle was opened with disposable repository/data under `/tmp/shika-tabs-gui.*`. Screen capture was unavailable, and the foreground PID guard blocked synthetic input when the isolated app was no longer frontmost. No native tab interaction or light/dark visual check is claimed as passed. The isolated process was stopped; the normal Shika process/data was not modified.

- [ ] New shows only the CLI tab; `+` and Cmd+T add shells in the same worktree, not new worktrees.
- [ ] Run Neovim in one shell and lazygit in another. Switch among all three tabs; contents, processes, unsaved agent drafts, and task status remain independent.
- [ ] Switch cards and return: each task restores its selected tab. Hidden shells continue draining output.
- [ ] Ctrl+Tab / Ctrl+Shift+Tab wrap tabs. Cmd+1 is the agent and Cmd+2 onward select shells; a missing number does nothing. Cmd+] / Cmd+[ still switch tasks; Cmd+N still opens New; Cmd+Shift+W closes the task. Plain `n` and `c` do nothing. Tab actions do nothing in pickers/dialogs or while busy, and Ctrl+Tab does not reach the CLI.
- [ ] Cmd+W and `×` close only a shell, including an exited shell. Agent tab has no close control and ignores Cmd+W. Closing one shell leaves the agent, other shells, worktree, and git state intact.
- [ ] Close an active shell, an inactive shell before the active one, and the last shell: selection and focus stay valid; numbered labels do not reuse closed numbers.
- [ ] First shell creation queues immediate typing; Ctrl+Q during startup stays on cards after completion. Failed startup removes only its new tab without stealing focus.
- [ ] Many tabs at 960x600: strip scrolls horizontally, keyboard-selected tab is revealed, `+` and Close task remain reachable, path truncates, metadata stays readable.
- [ ] Light/dark and glass: selected tabs, close hover, tooltips, path row, and terminal backgrounds follow existing tokens. Empty title-row space still drags/double-clicks the window.
- [ ] Connected tabs, 2026-10-05: the active tab reads as one surface with the path row and terminal below it, with no seam or line under it, in solid light/dark, sidebar-only glass, and glass covering the terminal (try 85% and 100%). Inactive tabs have no fill until hovered. `×` shows on the active shell and on hover only, without moving the label. `+` sits right after the last tab and stays visible when tabs overflow. Close task lines up with the tab labels. Empty space above the tabs drags the window. Unit test `the_active_tab_matches_the_terminal_in_every_mode` covers the color math. The author reviewed the debug bundle with disposable data and approved the look; which translucency modes were tried was not recorded, so this stays open for a full pass.
- [ ] Cancelling Close leaves the shown tab in place and does not open a shell, including when the tree is dirty or commits are unpushed. Confirmed Close task stops every terminal; quit retains worktrees and does not restore live tabs.

## Acceptance record, 2026-10-04

The MVP acceptance flow was exercised with two disposable git repositories and the installed, authenticated Claude Code and Cursor CLI. App data was isolated.

- PASS: The app opened with open discovers both binaries under ~/.local/bin through the login-shell PATH.
- PASS: Claude and Cursor launch in separate Shika worktrees. Terminals measure their pane before the PTY starts.
- PASS: Real Claude tool output, multiple-choice questions, keyboard answers, and Cursor task output render in their own terminal UI.
- PASS: An unsent prompt survives switching cards. Hidden PTYs drain. Terminal typing does not trigger card shortcuts. Ctrl+Q restores navigation. Escape is typed into the terminal.
- PASS: The first prompt updates title and branch. The worktree directory stays fixed.
- PASS: About two seconds of quiet changes Working to Ready to check.
- PASS: A native notification arrives while another app is active. The author saw and clicked it; the delegate recorded the expected session ID and Shika selected that card. Notification permission was enabled with approval.

## Notification sound

- [ ] A ready notification plays the system alert sound while another app is active, and also when Shika is in front.
- [ ] Settings can turn the sound off. The banner still arrives, and the choice survives a relaunch.
- PASS: Four cards collapse to three; keyboard navigation reveals the hidden card.
- PASS: Shell status and staged diff show task changes. Shell commit and push leave the card open.
- PASS: Closing a clean pushed task removes its worktree, retains its branch, and leaves the other CLI alive.
- PASS: Dirty close hides Push. Cancel focuses the task shell with work intact. After a shell commit, close offers Push.
- PASS: A rejecting local remote causes a toast and retains the card and worktree. Retrying pushes and closes only that task.
- PASS: Quit preserves projects and worktrees. Relaunch restores projects without live sessions and lists leftovers. Explicit discard removes a leftover worktree and branch.
- PASS: Two repositories add through the native folder picker and survive relaunch. A nested folder resolves to its repository root and duplicate projects are prevented.

## Appearance settings, 2026-10-04

The author checked the first version by eye and it looked good. Typed values and the wider ranges (opacity 0 to 100, blur 0 to 255) are not yet checked by eye.

- [ ] At 100% opacity the window looks as before and blur has no effect.
- [ ] Below 100%, the sidebar shows the blurred desktop. Blur 0 is see-through without blur. Raising blur softens the desktop behind.
- [ ] Sidebar only keeps the terminal and its header opaque. Sidebar and terminal makes both translucent, with CLI-colored cells still opaque and text readable.
- [ ] Changes apply live from the dialog, keyboard and mouse, and survive a relaunch.
- [ ] Typing digits or clicking the number edits it. Enter applies, Escape cancels, 300 becomes 255, and blank keeps the old value.
- [ ] Font size changes the terminal text from 8 to 32. The default is 14. h / l steps by 1, a typed value such as 13 or 12.5 applies on Enter, live cards resize, a new card uses it, and it survives a relaunch.
- [ ] The title bar shows Shika on the left and a settings gear on the right. Hovering the gear shows Settings ⌘,, and clicking it opens the dialog. Dragging the bar moves the window.
- [ ] The title bar uses the same opacity and blur as the sidebar. At 100% it is solid. Below that, the blurred desktop shows through the whole bar, including above the terminal.

## Branch names from the CLI title, 2026-10-05

Checked without the GUI: the installed Claude Code (2.1.289) and Cursor CLI (2026.10.01) were started in disposable worktrees under `/private/tmp` with the launch args in `AGENTS.md` and given one conversational prompt. Each wrote its session title about 1.1 seconds after Enter: Claude "Shika settings dark mode toggle", Cursor "Shika Dark Mode". Shika's readers found both, and the slugs in project `shika` were `settings-dark-mode-toggle` and `dark-mode`.

To check in the built app, with isolated data and a disposable repo:

- [ ] With Claude, the branch shown on the card starts as the prompt slug and becomes the CLI title within a few seconds. The card title becomes the CLI title. `git branch --show-current` in the shell agrees, and the folder stays `shika-draft-<id>`.
- [ ] The same with Cursor.
- [ ] A prefix such as `dev` set in Settings gives `dev/<title>` on the next card. Enter or a click edits it, Escape cancels, and it survives a relaunch.
- [ ] A branch pushed before the title arrives keeps its name; the card still takes the title.
- [ ] Clearing a few words with Option+Backspace before the first Enter leaves them out of the first branch name.

## Base branch, 2026-10-05

Checked with isolated app data, a disposable repo, and a local bare remote with `main` and a `dev` one commit ahead (only on origin). This session had no Accessibility permission, so no synthetic key could reach any app. A scratch-only copy of the app (not in the repo) called the same handlers the keys and clicks call (`open_base`, `apply_base`, `picker`, `launch`, `close`) and saved frames with GPUI's `render_to_image`.

- PASS: The header shows `main` after the path with no base set, and `dev` once set. With a saved base that no longer exists, the label is hidden.
- PASS: The dialog opens empty with `main` as the placeholder and "Use default branch", or prefilled with `dev` and "Set base branch". `nope` shows "No branch named nope on origin or locally." and stays open. `dev` saves `"baseBranch": "dev"` and closes.
- PASS: The picker footer reads "branches from `dev`".
- PASS: With a newer commit pushed to origin's dev from another clone, opening the picker fetched it, and New with Claude Code started at that commit, with no upstream and `baseRef` in `worktrees.json`. Close on that Waiting card removed the worktree and the draft branch at once.
- PASS: With the saved base renamed to a missing branch, New showed the toast "Base branch gone not found." and created no worktree.
- PASS: Dark, light, and dark glass render the label, dialog, error, and picker footer with existing tokens.
- [ ] `b` with a project header or a card selected opens the dialog; typing in the field runs no card keys; Enter applies; Escape cancels.
- [ ] The dialog lists local and origin branches. Typing filters by prefix. Up and Down move the highlight, Enter sets the highlighted branch, a click sets that branch, and a name that is not listed is fetched from origin. Empty with no highlight uses the default. The main checkout's branch is marked "checked out" and is not selected on its own.
- [ ] A click on the header label opens the dialog; hovering it shows "Base branch b".
- [ ] A fresh card on a dev base shows no diff stat once Ready, and a commit in the shell shows its own stat and makes Close ask.

## Command keyboard flow

Implemented with automated coverage for agent-only traversal (headers, wrapping, no agents, one agent, and missing selection), minimal selected-row scroll adjustment, and terminal Command-key isolation. Validation passed: cargo fmt --all --check, cargo test --workspace (166 tests: 97 core, 46 terminal, 23 app), strict Clippy, a debug .app build, and strict bundle signature verification. GUI checks below remain unverified:

- [ ] Cmd+T, Ctrl+Tab, and Cmd+1 through Cmd+9 work from both the cards and a terminal and focus the destination. Cmd+Enter does nothing. On first shell open, immediate typing arrives in the shell, not the agent. Ctrl+Q during startup stays on the cards after startup completes.
- [ ] Cmd+] / Cmd+[ skip headers, wrap across projects, scroll the selected card into view, and preserve terminal versus card focus. Each task keeps its agent/shell choice and draft.
- [ ] In a sidebar taller than the viewport, j/k and Command navigation reveal the selected header/card with minimal scrolling. Manual scrolling is not reset by terminal output or timer redraws.
- [ ] Cmd+N opens New for the current project from either surface. Escape returns to that exact terminal; launching focuses the new agent. Plain `n` on the cards does nothing.
- [ ] Cmd+Shift+W closes a clean idle task with no dialog, and still asks when the tree is dirty, commits are unpushed, or the agent is working. It does nothing while a dialog is open and does not reach the CLI. Cmd+W still closes only a shell. Plain `c` does nothing.
- [ ] Cmd+, then Escape returns to the terminal that opened Settings. Base branch apply/cancel restores previous focus. Cancelling Close returns to the tab that was showing and does not open or select a shell.
- [ ] Command flow shortcuts do nothing while an overlay is open, including text editing, and never send input to the PTY. Escape and ordinary CLI bindings still reach the CLI.
- [ ] The Agent menu lists shortcuts. New and agent/shell tooltips show their Command keys. Check light and dark appearance.
- [ ] Settings, Keyboard: set Hide or show changes to ⌘R. ⌥⌘B stops opening the panel, and ⌘R opens and closes it from the cards, a terminal, and the panel. The toggle tooltip and the View menu show ⌘R. Set Go to agent 1 to ⌘1. ⌘1 selects the first card in the column and no longer jumps to a tab. With fewer than four cards, ⌘4 does nothing. Escape cancels a recording. ⌘N is refused. Delete clears the row.

## Native and Prefix shortcut styles

Native GUI checks pending. Test with isolated app data and a disposable repository.

- [ ] Native is the default: Cmd+N and Cmd+W work, and Ctrl+B reaches the shell. Select Prefix under Settings > Keyboard > Shortcut style, quit, and verify it stays selected after relaunch. Existing shortcut recording and clearing preserve the style. Switching back to Native restores Cmd+N and Cmd+W immediately.
- [ ] Ctrl+B shows a hint. Then `n` opens the ordinary New picker from cards, terminal, and Changes; Escape restores opening focus. Plain `n` still types in the terminal. Then `x` closes the selected shell only; when the pinned tab is selected it does nothing. In Prefix, Cmd+N and Cmd+W do nothing, but menu items and mouse controls still work. Check the Projects `+` tooltip, empty terminal hint, active shell close tooltip, and Agent menu show no stale Command keys.
- [ ] Ctrl+B twice sends exactly one Ctrl+B to the active terminal (for example, moves back one character at a shell prompt). Holding Ctrl+B does not do this. No suffix reaches the PTY for a recognized app action.
- [ ] Escape cancels without sending Escape to the terminal; the next Escape reaches it. Try an unrecognized letter, Cmd+B, Ctrl+Tab, a click, switching apps, and waiting two seconds: none leaves a pending prefix. Keys still do their normal actions afterwards.
- [ ] A New prompt, the Lead composer, IME composition in the terminal, and confirmation dialogs retain normal input. Check the hint and the Settings row at minimum window width in light and dark.

## Optional worktree preparation

Checked the built debug `.app` opened with `open -n`, isolated `--data-dir`, a disposable repository, and native macOS keyboard input. The foreground process was checked before each input. The real Claude CLI was started only after successful setup, at its workspace-trust prompt; no model prompt was sent and no actual dependency installation was performed. Normal app data was not used. Light/dark appearance was restored after screenshots.

Evidence: `/private/tmp/shika-preparation-ui-iy5Ih7/` contains the reusable check script, JSON report, logs, screenshots, and captured approval/journal JSON. Disposable repositories and test data were removed after verification. This evidence is machine-local, not committed, and may disappear. Contributors can reproduce the flow with the versioned fixture recipe and test map in [worktree preparation](docs/worktree-preparation.md#reproducible-native-smoke-fixture).

- PASS: New shows the exact configuration for approval before a worktree is allocated. Escape cancels. Approval persists locally.
- PASS: Two cards run setup concurrently; a third shows Waiting for setup slot. Keyboard cancellation removes its untouched queued worktree without disturbing the other jobs.
- PASS: Nonzero setup stops before the agent starts. Both failed cards remain readable, with output and Retry setup. Their untouched worktrees are removed.
- PASS: `r` retries into a fresh worktree without asking again for unchanged configuration.
- PASS: Changing configuration asks again, before allocation; cancel keeps the existing task intact.
- PASS: Selected ignored local files are copied and the setup marker exists before the real CLI starts. Ctrl+Q and ordinary idle-card close remove that prepared worktree.
- PASS: Quit during setup stops the setup process group and keeps the pending worktree journaled.
- PASS: Approval and failure controls are readable in light and dark appearance. The terminal keeps its dark background.
- AUTOMATED: Consent changes/persistence, invalid/oversized/nonregular configuration, independent copy permissions, missing/unsafe paths, source/destination symlinks, source-only ignore rules, command order, preserved edits/files/commits, timeout, pre-start cancellation, descendant termination, setup-slot limits, shutdown/project removal, abandoned launch preservation, unrelated-session responsiveness, and setup-input/startup-query isolation.
- [ ] Mouse Cancel setup from a focused setup terminal restores card navigation. Mouse Retry setup behaves like `r`.
- [ ] A setup completes while another live terminal or dialog has focus, without stealing it; test the hidden fourth card and selected-row scrolling as well.
- [ ] Long configuration and copy paths remain usable at the minimum window size, including scrolling the approval dialog.
- [ ] Exercise a real project's dependency installation and all four CLIs, including existing shells, prompts, branch naming, notifications, dirty close, and pushed close after preparation. These are not claimed as new GUI acceptance passes.

Validation passed: cargo fmt --all --check, cargo test --workspace (191 tests: 119 core, 46 terminal, 26 app), strict workspace Clippy, debug `.app` build, and strict bundle signature verification. The broader existing GUI/IME checks below and above remain as recorded.

### Documentation follow-up

The contributor guide's local links/anchors, JSON examples, shell syntax, and regression-test symbols were checked. Its fixture setup and command were exercised in a disposable Git worktree, then removed; no app or model was launched for this documentation check.

- PASS: All 22 preparation tests with `--test-threads=1`, plus both app host tests for setup-input suppression and prepared-agent startup replies.
- HISTORICAL TEST-HARNESS ISSUE (resolved in first-New follow-up below): The initial parallel preparation rerun passed 21 tests and failed one in `Fixture::new` with `AlreadyExists` while creating `repo with spaces`, before setup. Its PID-plus-timestamp directory naming permits a parallel collision. That docs-only pass recorded a serial diagnostic workaround and the need for atomic unique-directory allocation, without fixing it. A serial pass does not establish that parallel validation is reliable.
- No additional native GUI acceptance results are claimed here. The original implementation validation above is historical evidence.

### In-app worktree setup editor

Settings > Projects > Worktree setup… now edits repository configuration on demand, with unsaved suggestions for missing configurations. The previous header/Agent-menu entries have been removed. No normal app data or personal repository was used in validation.

Validation after the Settings/suggestions follow-up: parallel workspace tests passed 477 tests (170 app, 240 core, 67 terminal; 1 existing ignored test), formatting and strict workspace/all-targets Clippy passed, and the debug bundle built and passed strict signature verification. The existing upstream `block` future-compatibility warning remains. Native acceptance is limited as noted below.

- AUTOMATED: New configuration/template saves do not run commands, create tasks, or grant consent. Changed commands still require approval; disable restores no-config launches without touching live tasks or other `.shika` files. Existing parsed-config consent survives formatting-only edits. Stale/invalid/oversized configs, invalid/duplicate/missing/tracked copy paths, and config/source symlinks are refused; failed saves preserve existing contents. Editor focus-row arithmetic covers empty/populated/error states, the 128-file/64-command limits, and removal shifts.
- PRIOR EDITOR STARTUP ONLY (before the Settings/suggestions move): A unique scratch bundle, with its data directory hard-coded to a disposable fixture and the editor opened through the real async load path, started without creating `.shika`. The temporary startup hook was removed afterwards. Evidence fixture: `/private/tmp/shika-setup-editor-WRh0st/` (machine-local). No agent or command was launched.
- BLOCKED: This harness has neither macOS Accessibility permission (`osascript is not allowed assistive access`) nor Screen Recording permission (`CGPreflightScreenCaptureAccess` false). No synthetic keystrokes were sent and no screenshots were obtained. Startup is not evidence of rendered or interactive acceptance.
- AUTOMATED SUGGESTIONS: Missing configuration stays unsaved/unapproved and is never used by New. Existing configuration (even empty) wins. Only root regular ignored `.env` / `.env.local` files are suggested; tracked, symlinked, directory, and production-specific files are skipped. npm/pnpm metadata cases cover frozen installs, explicit lock-less installs, both npm lock types, mismatches, competing/unsupported managers, unknown toolchains, malformed/oversized/nonregular/symlinked metadata, and no dependency/script execution. AUTOMATED (2026-11-19): Yarn 1 and 2+ (by `packageManager` version or `.yarnrc.yml`), Bun (both lock types), `yarn@1` with `.yarnrc.yml`, a non-numeric Yarn version, a symlinked `.yarnrc.yml`, root and `ios/` Podfiles with and without a Gemfile naming cocoapods, both Podfiles, symlinked Podfile/Gemfile/`ios`, and `.worktreeinclude` literal, duplicate, glob, negation, directory, `..`, `.git`, tracked, nonignored, missing, and symlinked entries, plus a symlinked `.worktreeinclude`; the suggested copy list passes Save validation. Settings section wrapping and editor focus-row mapping are covered by app tests, not native interaction.
- [ ] Verify Settings Projects lists multiple/empty projects and name/path targeting; no header/Agent-menu setup control remains. Save/cancel/disable returns to the same Projects row; Done restores original terminal/card focus and selection. Opening/cancelling a suggested draft leaves no folder/file or approval.
- [ ] Add/remove paths and ordered commands, paste Unicode/spaces, edit timeout, navigate every field/button with Tab and Shift+Tab, and verify long/minimum-size setups scroll the focused row into view. Check IME Enter/Escape/composition and Save/Cancel by mouse.
- [ ] Save a copy-only setup and a setup-command configuration, exercise New approval and independent copies, then Cmd+T and run a dev server manually. Reject tracked/missing/symlink paths and invalid timeout without losing the editor.
- [ ] Change/delete config externally while editing; save/disable refuses stale snapshots. Disable leaves other `.shika` files/live task files unchanged. An in-flight preparation retains its existing final config fence.
- [ ] Inspect empty/suggested/saved/error/busy/disabled states in light, dark, derived themes, glass, and the minimum window size. Check ambiguity/unsafe-metadata guidance, editable/removable suggestions, no supplementation of existing config, and manual nested/monorepo setup. Capture screenshots for the PR.

### First-New per-project setup onboarding

First author-created New for an unconfigured/unreviewed project now offers a compact read-only suggestion preview. Save, approve and start combines explicit saving/consent with normal launch; Customize expands the native editor; Start without setup remembers only a local project preference. Existing config, Retry, Lead, and its workers keep their previous launch/approval paths. No normal app data or personal repository was used in automated validation.

Validation: parallel workspace tests passed 487 tests (172 app, 248 core, 67 terminal; 1 existing ignored), formatting, strict workspace/all-targets Clippy, debug bundle build, and strict signature verification. The six onboarding integration tests also passed five repeated parallel runs. The upstream `block` future-compatibility warning remains. Native interaction is still unverified under the permissions limitation above. The updated debug app was opened with a fresh disposable **First-New fixture** at `/private/tmp/shika-first-new-demo-9OgZnM/` and isolated `--data-dir`; it has ignored `.env.local`, a committed dependency-free npm lockfile, and `npm run dev` serving a local test page on an available port. No setup, server, agent, or model prompt was started by automation. This machine-local fixture may disappear and is not native acceptance evidence.

- AUTOMATED: Core preview leaves repository and app-data bytes unchanged and allocates no worktree/session; native pre-allocation UI remains a check below. Skip persists independently per project and across reopen, creates no config, and never grants approval; configured files that appear after preview are refused. The skipped project's ordinary core launch performs no inferred copying/setup. Settings can still suggest defaults later.
- AUTOMATED: Combined save/consent stores the exact config without executing or allocating; normal launch copies files and runs setup before CLI startup, and repeats preparation in independent fresh worktrees. Changed config still needs consent, and Disable does not cause a renewed onboarding prompt. Invalid/stale drafts grant no consent. A simulated local approval write failure leaves a saved but unapproved config and starts no command/worktree/session.
- AUTOMATED: Legacy project records deserialize safely; prior approvals suppress redundant onboarding. Compact/customized focus-row arithmetic covers empty/suggested/error states and maximum row counts. These do not establish native focus dispatch or rendered scrolling.
- RESOLVED TEST-HARNESS ISSUE: The earlier PID/timestamp fixture collision reproduced during the initial onboarding parallel test run. Fixtures now reserve roots exclusively with `create_dir`, PID/timestamp/counter, and collision retries instead of adopting existing directories. Full parallel validation and repeated onboarding runs passed after the fix; no serial-only acceptance claim.
- [ ] First New shows this project's paths/commands/timeout/trust warning before allocation. Review two projects with different env files and installer defaults; approval/skip in one must not affect the other. Saved config (including empty) goes straight to ordinary approval, not detection.
- [ ] Default focus is save/start.
- [ ] A disposable React Native style repo (`package.json`, `yarn.lock`, `ios/Podfile`, a root Gemfile naming cocoapods, and an ignored file listed in `.worktreeinclude`) shows that file, `yarn install --frozen-lockfile`, then `cd ios && bundle exec pod install` in the review, and Save, approve and start runs both installs before the CLI starts. Repeat with a Yarn 2+ project (`--immutable`) and a Bun project.
- [ ] A project with nothing to suggest (no ignored root `.env` / `.env.local`, no package-manager, Podfile, or `.worktreeinclude` metadata) starts New with no review, writes no `.shika/worktrees.json` or `worktreeSetupReviewed`, and shows the review on a later New after an ignored `.env.local` appears. AUTOMATED (2026-11-19): `preparation_onboarding_offers_review_only_when_something_is_suggested` and `first_new_reviews_setup_only_when_something_is_suggested`; the native flow is unchecked. Test fresh versus held/repeated Enter, Tab/Shift+Tab, Customize, native clipboard/IME, mouse actions, errors, long root paths, wrapping footer, minimum window size, and light/dark/derived/glass themes.
- [ ] Cancel returns to the same CLI picker/project/index without recording a decision or changing card selection; picker cancel restores the original terminal/cards. Save/start and skip launch the selected CLI. Reopen isolated data to confirm no repeat notice; Settings can configure a skipped project later.
- [ ] Change config externally after preview, including during save/approval. No stale overwrite or unintended command executes. Complete the real-install, Cmd+T dev-server, localhost link, and all-provider checks recorded above before claiming native acceptance.

### Opt-in node_modules clone

`"clone-dependencies": true` clones the main checkout's `node_modules` folders into a new task copy-on-write, after copy-files and before setup commands (plan item 6, 2026-11-19). No normal app data or personal repository was used as a task; the syscall measurements below only read an existing `node_modules` and cloned it into the session scratch directory.

- MEASURED (syscall only, not in-app): on Apple Silicon with macOS 26, a 76,000-entry `node_modules` cloned to an identical tree (`diff -rq`) in 1.1s with one directory `clonefile`, 7.1 to 7.5s with a per-file `clonefileat` walk, and 10.0s with `copyfile(3)` `COPYFILE_CLONE | COPYFILE_RECURSIVE`; a 41,000-entry folder took 0.8s with the directory clone. `fclonefileat` from an `O_NOFOLLOW` directory descriptor clones a whole tree. `COPYFILE_CLONE_FORCE | COPYFILE_RECURSIVE` returned `EINVAL`.
- AUTOMATED: `preparation_clone_tests.rs` covers the clone before setup commands (root and workspace folders, relative links kept, `.cache` and `.vite` dropped, copy-on-write independence, a clean `git status`), each skip (a changed root or workspace `package.json` or lockfile, no main-checkout `node_modules`, an unignored workspace folder), links into the main checkout (absolute and climbing relative) removing only that clone, links outside the repository kept, an unreadable folder falling back to setup, a symlinked source never followed, consent with and without the key, and suggestions only for pnpm/Yarn/Bun locked installs. Unit tests cover link resolution, an existing target, and the setup output text. Focus-row arithmetic covers the new Dependencies rows.
- PASS: Workspace tests (315 app, 453 core with one existing ignored, 67 terminal), formatting, and strict workspace/all-targets Clippy. The existing machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis` assertion (Claude resolves to `/opt/homebrew/bin/claude`) fails here as on the previous commit and was skipped. No app bundle was opened.
- [ ] Time a disposable React Native style repo (pnpm or Yarn, `ios/Podfile`) from New to CLI start with the clone off and on, with a real install in setup. Record both.
- [ ] A task on another volume than the main checkout (a project on an external APFS or non-APFS disk with `.worktrees/` there, versus a symlinked `.worktrees`) reports the skip and installs normally.
- [ ] Settings > Projects > Worktree setup… shows Dependencies and the Clone node_modules switch; Tab reaches it between Add command and the timeout, Enter, Space, and a click toggle it, and the `npm ci` warning appears and disappears as commands change. First-New review shows the clone fact between the copy and run lists, and the approval dialog lists it. Check light, dark, derived themes, glass, and the minimum window.
- [ ] Cancel and Quit during a clone of a large `node_modules`: Cancel removes the untouched tree, Quit keeps the journaled tree, and a clone still being checked stays in the task's Git admin folder (`shika-clone/`), never in the task.

### Setup contributor documentation follow-up

Expanded the canonical preparation guide with the feature's evolution and rationale, configuration/consent/preference routing, editor/save boundaries, first-New debugging and isolated reproduction, and contribution guardrails. Contributor index/links and lifecycle docs now point to this material. This follow-up changes documentation and stale source comments only; it claims no additional native acceptance.

- PASS: 94 local Markdown links/anchors, seven shell-block syntax checks, two JSON examples, and all 36 named regression-test references validated against this checkout.
- PASS: Parallel targeted tests: 38 core preparation, 10 project/migration, and four editor focus-layout tests; formatting and diff whitespace checks passed.
- PASS: The versioned first-New fixture's setup portion was exercised in a disposable repository and temporary Git worktree: missing config, committed ignore rules, independent fake env copy, and the example finite setup command. Its fixture was removed. No app, installer, agent, or model was launched by this documentation check; this is not proof of native onboarding or descriptor-relative copier behavior.
- The previous 487-test workspace/bundle results remain historical implementation evidence. All pending GUI, all-provider, real-install, and browser-workflow checks above remain pending.

## Automated checks

Workspace tests cover PTY streaming, hidden terminal drains, terminal input, git exclusion, branch renaming, CLI title reading (sample, missing, and broken files), branch slugs without the project name, prefix cleanup, renames that skip taken and pushed names, the title watch timing, Option+Backspace in prompt capture, journal updates, base branch start points (origin, local, missing, unset with origin/HEAD, a changed base, a vanished base, fetch freshness, a dead remote, and waiting for the picker fetch), unpushed commits, failed pushes, branch retention, safe close, branch-switch refusal, and leftovers. All use temporary app data and repositories.

Final checks passed: cargo fmt --all --check, cargo test --workspace (158 tests: 92 core, 46 terminal, 20 app; base branch tests added 2026-10-05), cargo clippy --workspace --all-targets -- -D warnings, and strict bundle signature verification.

IME candidate placement, sustained typing feel, and the broader terminal matrix remain human checks in crates/shika-terminal/MANUAL_CHECKS.md. They are not claimed as acceptance passes here.

## External branch renames

- [ ] In an isolated app session, rename the task branch in its shell. Within a few seconds the card shows the new branch, while the title and worktree folder stay unchanged.
- [ ] Commit, rename, push, create/merge a PR, then press Cmd+Shift+W. The clean pushed task closes and its local branch remains.
- [ ] Rename with dirty files or unpushed commits. Close still asks; dirty work cannot be pushed, cancel keeps work, and explicit discard removes the renamed task branch.
- [ ] Switch to an unrelated branch with unpublished work, or detach HEAD. Close refuses safe recovery and preserves the worktree. A safe attached switch uses the separate confirmation below.

Automated core tests exercise these Git lifecycles in disposable repositories. GUI checks above remain pending.

## Branch-switch close

Implementation validation after merging the latest main (PR publishing and themes): parallel `cargo test --workspace` passed 309 tests (165 core, 78 app, 66 terminal); formatting and strict workspace/all-targets Clippy passed. The debug bundle built and passed strict signature verification. The upstream `block` future-compatibility warning remains. Core recovery tests use disposable repositories and local bare remotes. Native GUI acceptance below is pending, not established by unit tests.

- [ ] Create a task, `git switch -c better-name`, commit and push with a local bare remote. Cmd+Shift+W shows both branch names, preservation facts, Cancel, and Close task. Enter removes the card/worktree/journal and keeps both local branches and remote refs.
- [ ] Repeat after merging into the base and with a push without `-u`. No need to return to the old branch.
- [ ] Put unpublished commits only on the original branch; switch to a clean published branch. Close refuses and names the original branch. Repeat with unpublished work only on the current branch.
- [ ] Dirty tracked and non-ignored untracked work blocks recovery. Detached HEAD and a deleted recorded ref also block it. Card/worktree/terminals remain.
- [ ] Switch while the agent is active. The safe confirmation warns about stopping its turn. Confirm stops the agent and every shell; Cancel stops none.
- [ ] Escape/click Cancel restores the opening card or terminal focus, including a selected shell. `d` and `p` do nothing in the recovery dialog; plain `c` does nothing on cards.
- [ ] Change a branch tip or HEAD, or create dirty work through an external process while the dialog is open. Confirm refuses stale/unsafe cleanup; cancel and retry obtains fresh verification.
- [ ] Existing genuine rename adoption, dirty/unpushed normal close choices, and empty draft branch deletion still work.
- [ ] Check light/dark, translucency, long branch/task names, narrow windows, and multiple live tasks. No new colors or styling values.

Contributor overview, safety limits, implementation map, and debugging: [docs/branch-switch-close.md](docs/branch-switch-close.md).

## Open-source presentation check, 2026-10-05

- PASS: `cargo fmt --all --check`, parallel `cargo test --workspace --locked --offline` (205 tests), and strict workspace/all-targets Clippy. The upstream `block` future-compatibility warning remains.
- PASS: Debug app bundle builds, includes Shika's MIT license plus Heroicons, Octicons, and JetBrains Mono notices, and passes `codesign --verify --deep --strict`.
- Native README/poster/share screenshot captured using isolated data and disposable `storefront`/`routekit` repositories. CLI output is simulated, explicitly captioned, and image metadata is stripped. This does not validate real provider flows or close outstanding GUI checks above.
- 2026-10-17: the README screenshot was replaced with the author's real capture of the app in frosted glass, resized to 2400px wide. The entry above then described only the poster/share image.
- 2026-10-24: removed that personal capture from the current tree after a privacy audit. The README again uses `site/img/demo-poster.png`, explicitly captioned as sample projects, simulated CLI output, and an earlier interface. Historical copies remain; no Git history was rewritten.
- 2026-11-06: replaced `demo-poster.png` and `og.png` with new native captures of the current interface (`shika-window.webp`, `shika-hero.webp`, `cards-*.webp`, `og.jpg`): release bundle, isolated data, sample repositories under `~/code`, real Claude Code, Codex, Cursor CLI (started by a Claude Code Lead), and Pi sessions, the forest painting as the background image with Halftone. Metadata stripped. The browser prototype was rewritten without a framework and its sample state mirrors the capture. This does not close outstanding GUI checks above.
- Browser prototype checked with independent shell buffers (`git diff` and `pwd`), switching back to retained output, and the dirty-close dialog hiding Push. Component checks also cover tab ownership, pinned agent close, focus restoration, Codex/Pi picker choices, three-card cap, and simulated commit/push close behavior. Browser-reserved shortcuts can require visible controls.

## Lead agent spike

Automated: control protocol and argument parsing (core), the control server over a real socket with a stand-in UI thread (token handoff, version refusal, a client that left), `wait` settlement bookkeeping, launch prompts as the first submission and the booting-turn rule (activity and host tests), and a per-launch base branch (core). Phase 2 adds automated tests for the doorbell (batching, never twice, each gate condition), the `send`/`key` guard, key and paste encoding, a pasted line plus Enter counting as one submission, `render_unified` and its cap, and the new commands' parsing and protocol round trips. Phase 3 adds tests for the `pr`/`close` parsing and round trips, the dialog refusal rules, the outcome-to-reply mapping and exit codes, and a socket round trip that waits for a stand-in author. None of this exercises a real CLI or the GUI. All items below are pending.

Use an isolated `--data-dir`, a disposable repository with a local bare remote, and a built `.app` opened with `open`.

Result 2026-10-09 (author, debug bundle, disposable `textkit` repo, Claude Code Lead, two Codex workers; the marker is gone now, workers sit under their Lead): the Lead ran `shika help`, started both workers from one goal, and they appeared marked "from Lead" with prompt names. Both showed Asking at once: Codex's folder trust dialog for a new repository, which the Lead could not tell from a real question, so it asked the author to "answer the prompts". After the author accepted, both workers finished, committed on their CLI-titled branches, and did not push. The Lead never reported: its `wait` had already returned the Asking events and it ended its turn, and nothing wakes an idle Lead in this spike (Claude Code's grey suggested reply "answered both, keep waiting" was not submitted). Follow-ups: a doorbell into the idle Lead, `shika read`, and a session-local Codex trust override. The boxes below stay unchecked until each is checked on its own.

Result 2026-10-09, second run (author, phase 2 debug bundle, fresh disposable `textkit`, Claude Code Lead, two Codex workers, same goal): both Codex workers started working at once with no trust dialog (the session-local trust override works in the app). The Lead stayed in its turn with `shika wait --timeout 300`, got word_count first and slugify on a second `wait` (each finish reported once), checked each with `shika diff` and `shika read --lines 60`, and reported without any author input: task ids, CLI-titled branches, what it verified and what it did not (it did not run the tests itself), a spec ambiguity, and the expected merge conflict. Both workers committed and did not push; the Lead's worktree stayed detached with no branch. Not exercised: the doorbell (the Lead never went idle while workers ran), `send`, and `key`. The `started` line shows the draft branch name, as documented.

Result 2026-10-09, third run (same session): asked to change slugify and end its turn without waiting, the Lead used `shika send` (513 characters plus Enter) on the Ready Codex worker and went idle. When the worker finished, Shika submitted `[shika] Workers changed: <id> "Add slugify with unit tests" is ready. Run shika wait.` into the idle Lead by itself; the Lead ran `wait`, `diff`, and `read`, and reported the new commit, behavior, and tests without author input. Doorbell delivery to an idle Claude Code Lead and `send` into a Ready Codex worker pass. Still not exercised: `key`, the doorbell gate conditions (draft, recent typing, pending wait), and other CLIs as Lead.

Result 2026-10-09, fourth run (author, phase 3 debug bundle, fresh disposable `textkit` with a local bare remote, Claude Code Lead, three Codex workers): the Lead started slugify, word_count, and a read-only README worker, waited, checked diffs (and `git merge-tree` for a conflict), and reported. `shika close` on the clean README worker closed it with no dialog (`closed`, exit 0). On the slugify worker (unpushed commit) the close dialog opened; Discard printed `closed (the author discarded the worktree and branch)`. On word_count, Push printed `closed (the author pushed the branch first)` and the branch was on the remote. `shika pr` on the already-closed word_count task was refused (`No task ... in this project.`, exit 1). Not exercised: the Create PR dialog through `shika pr` (needs a GitHub remote; the author will test it), focus return after each dialog, and the refusal while another overlay is open.

Report-delivery regression evidence (2026-10-13): the installed Codex 0.162.1 `exec_command` tool, with its default login shell, lost the injected command directory and returned `command not found: shika`, while Shika credentials remained present. `scripts/check-lead-reports.py` reproduces this against a local synthetic Responses server, then verifies three concurrent workers reporting through the real Shika client and a stand-in control server via a shell-quoted absolute executable (spaces and a quote in the path). Five consecutive repeat runs passed. No paid model requests, real credentials, normal app data, or global configuration writes. This is not GUI or Claude Lead acceptance. App regression tests pass for three-worker batching, late/updated report delivery after Ready, idempotent retries, fast reports before submission consumption, and abandoned waits releasing the bell gate. Workspace validation: 552 passed, 1 existing ignored.

Remaining native regression: a Claude Code Lead with three Codex workers must account for all three without author input, both while actively waiting and after going idle. Also exercise a report arriving after a delivered Ready event and an interrupted long `wait`; confirm a single appropriate wake-up and no interference with an author draft. The existing unchecked GUI items remain pending.

Result 2026-10-09, fifth run (author, worker-report build, fresh disposable `textkit`, Claude Code Lead): given "I want textkit to have slugify and word_count", the Lead chose defaults instead of asking (acceptable for a clear goal) and stated them in its summary. It started one Claude worker for both, which ran `shika report`; the report appeared in `wait`, and the Lead checked only `diff --stat` and `status`, quoted the worker's test claim and commit, and said it had not run tests or read the code. The worker's report named the branch from before Shika's CLI-title rename; the Lead noticed, and the guide now says Shika's `branch=` is authoritative. Repeated copies of earlier output at different widths in the Lead's scrollback are Claude Code redrawing after a resize, not Shika.

- [ ] Cmd+L (and Agent > New Lead…) opens the picker titled "New Lead" with the base in the footer when the project has no saved Lead. Enter starts the CLI; the card is selected in the Leads section above Projects, reads the project name with "<CLI> · Lead" on line two, and its terminal has focus. Cmd+L again selects and focuses the existing Lead instead of opening the picker.
- [ ] A fresh Lead is instant and idle: it shows Waiting with no turn, nothing is typed into it, and no Ready notification arrives until the author talks to it (Claude Code, Codex, and Pi). Only a fresh Cursor Lead starts a turn, from its bootstrap prompt. The Lead knows the guide without `shika help` (ask it what its rules are).
- [ ] The Lead has no diff stat, no Create PR, no `+` tab; Cmd+T and Cmd+Shift+P show a message; the Changes panel says the Lead does not change files. No error toast appears during idle, Ready, or the CLI title delay.
- [ ] From the Lead, `shika tasks` (empty), then `shika new --cli codex <prompt>` twice. Both worker cards appear indented under the Lead in the Leads section and named from the prompt, with no "from Lead" text, without taking selection or focus while typing in the Lead's terminal. Each branch is named from its prompt, then from the CLI title.
- [ ] Workers show Working with a running timer, not Waiting, and do not turn Ready during CLI boot (try a slow-starting CLI). A trust or permission dialog at launch shows Asking.
- [ ] `shika wait` returns when a worker is Ready, once per finish; a second `wait` does not repeat it. `--timeout 5` while a worker still works returns "timed out" and lists it. Ask a worker to do a second turn from its own terminal; the next `wait` reports it again.
- [ ] A fifth `shika new` is refused with the reason. `--cli` for a missing CLI is refused. A project whose setup needs approval is refused and no dialog opens; after the author approves with Cmd+N, `new` works and shows setup progress on the worker card.
- [ ] `shika new --base <branch>` starts from that branch without changing the project's base in the dialog or `projects.json`. A missing branch is refused.
- [ ] Closing a live Lead: see the Stop and Forget checks below. Running `shika tasks` from a stale shell after Stop is refused.
- [ ] Removing the project closes the Lead and its token, and its resting row goes with the project. Quitting the app removes the `shika-control-*` directory in the temp dir and keeps `<data dir>/bin/shika`.
- [ ] `shika tasks` outside a Lead terminal prints "shika commands run inside a Shika Lead or Lead-started worker terminal." and exits 2. A shell tab in a worker has no `SHIKA_SOCKET` or `SHIKA_TOKEN`.
- [ ] Doorbell: with a Lead idle (Ready) and two workers that finish about together, one `[shika] Workers changed: ...` line appears in the Lead's terminal, submitted (the Lead card shows Working and its timer runs), and the Lead runs `shika wait` and reports. Try Claude Code, Codex, Cursor CLI, and Pi as the Lead; Codex must submit rather than leave the line in its editor.
- [ ] Doorbell does not ring into a Working or Asking Lead, while text is typed and unsent in the Lead's terminal, or within about 3 seconds of typing; it rings after the draft is sent or cleared. A pending `shika wait` resolves the finish instead and no line appears. The same finish never rings twice.
- [ ] Two workers both Asking on a trust dialog (the 2026-10-09 case): the Lead runs `shika read <task>`, accepts with `shika key <task> enter`, and both continue. A real question is answered with `shika send` or put to the author naming the task. Nothing destructive is approved.
- [ ] `shika read <task> --lines 50` shows the screen plus scrollback; the author's terminal view does not scroll, lose its selection, or flicker. A hidden worker reads the same.
- [ ] `shika diff <task>` and `--stat` match the card's diff stat and Changes panel (renames, an untracked file, a binary file). A very large change is cut with a note naming the worktree.
- [ ] `shika send <task> <text>` on a Ready worker starts a turn (Working, timer, Ready notification). While it is Working, `send` is refused and `shika key <task> escape` interrupts it. With the author's text typed and unsent in that terminal, `send` and `key` are refused. A task the author started is refused. The Lead's `shika tasks` lines end with the worker's `path=`.
- [ ] Arrow keys sent with `shika key` move a selection in a CLI menu (Claude Code, Codex, Cursor CLI, Pi), including when the CLI uses application cursor keys.
- [ ] `shika pr <task>` (protocol 6, no dialog) on a Ready worker with uncommitted edits, in a purpose-made GitHub test repository: no dialog opens and selection, focus, and any open Settings or picker stay as they were; the author can move between cards meanwhile. The command prints the URL, the commit is titled with the task title, the PR targets the task's starting base with a `gh --fill` body, no browser tab opens, and the card shows `#N`. With `--title "..." --body "..."` the PR has that title and body. Run it again for a branch that already has an open PR: the same URL is printed and that PR's title and body are unchanged.
- [ ] `shika pr` is refused with a reason while the worker is Working or Asking, for a card the author created, for a task whose starting base is not on GitHub (`refused: The task's starting base ...`), and while the author has Create PR, Close, or Switch agent open for that same task (Settings or another task's dialog does not refuse it). While it publishes, Cmd+Shift+P, Close, and Switch agent on that card show "The Lead is publishing this task. Try again when it finishes." and the Lead's `send`, `key`, `close`, and a second `pr` on it are refused the same way.
- [ ] `shika pr` with a failing publish (for example `gh` signed out or a rejecting remote) prints `error: Could not publish PR: ... Completed commits and pushes were kept.` (exit 2), the card is no longer marked publishing, and running it again after the fix publishes and prints the URL. Quitting the app mid-publish ends the command with an error rather than hanging.
- [ ] `shika close <task>` on a clean, pushed, idle worker prints `closed` with no dialog; the card goes, the Lead keeps selection and focus, and a fifth `shika new` works again. With uncommitted edits, unpushed commits, or a Working worker, the Close dialog opens on that card and the command blocks. Discard prints `closed (the author discarded ...)`; Push (clean tree) prints `closed (the author pushed ...)`; Cancel prints `refused: The author cancelled.` The worker's shown tab stays. A branch-switched worker offers recovery and prints the recovery outcome. Focus returns to the Lead in every case. `shika close` on the Lead's id or an author-created card is refused.
- [ ] Light, dark, and glass: the Leads and Projects labels, the resting Lead row and its terminal message, the Stop and Forget dialogs, the resting menu, and the picker footer read correctly, with no new colors.
- [ ] Worker reports: a Lead-started worker's prompt ends with the blank-line-separated footer using the absolute, shell-quoted Shika executable, requires the `reported` acknowledgement, and says not to push. Its card and branch are still named from the Lead's first prompt line. A `shika send` to a worker adds no footer.
- [ ] When a Lead-started worker runs `shika report "..."`, the text appears under its task line in the Lead's `shika wait`, `status`, and `tasks`, and the doorbell line reads `... is ready (reported)` without the text. A worker that finishes without reporting shows no report. After the Lead `send`s the worker a new instruction, the old report is gone until it reports again.
- [ ] `echo $SHIKA_TOKEN` in a Lead-started worker's agent terminal (ask the CLI to run it) is set, and is empty in that worker's shell tabs and in any card the author created with Cmd+N. In the worker, `shika tasks` and `shika read <id>` print `refused: Workers can only run shika report.` (exit 1), and `shika help` prints three lines. A Lead running `shika report x` is refused.
- [ ] The Lead's default check is the worker's report plus `shika diff <task> --stat`: it does not read the full diff or the screen unless the report is missing or the stat looks wrong. If the report omits test results, the Lead asks the worker with `shika send` to run them and report. Its final summary says what each worker reported and what nobody verified.


### A Lead that outlives the app

Native checks not yet run. Use `--data-dir` with a disposable repository (and a local bare remote), a built `.app` opened with `open -n`, and each CLI in turn.

PR #76 review hardening, automated evidence only: `cargo test --workspace` passes (app 203, core 368 with 1 ignored, terminal 67), fmt and clippy (`--all-targets -- -D warnings`) pass, and the debug bundle builds. Regressions cover missing/corrupt/redirected Lead gitfiles, sibling and foreign Git identities, colon-containing paths, late Codex lookup commits after Stop/Forget/replacement, duplicate lookup results, idle Lead submissions without naming, and refusal of task-close shortcuts for Leads with detached commits. One initial full run failed the existing concurrent `installing_the_command` symlink test; it then passed a rerun, five additional focused runs, and the final full workspace run. No normal app data or paid provider calls were used. This does not establish any native check below.

- [ ] First typed goal on a fresh Claude/Codex/Pi Lead and on a resumed Lead starts Working without a naming error toast; its terminal header and notifications still name it Lead. A restart summary submitted before the first typed goal also leaves the title unchanged. Ordinary tasks still name from the first prompt.
- [ ] Instant idle start per CLI: Cmd+L with Claude Code, Codex, Cursor CLI, and Pi. Claude Code, Codex, and Pi show Waiting at once with an empty prompt and no typed text; Cursor starts its bootstrap turn. No `shika help` line is typed. Ask the Lead to state its rules; it answers from the guide.
- [ ] Leads section layout and key order: with two projects, one with a live Lead and its workers, one with a resting Lead, the list opens with "Leads", the live Lead, its workers indented 16, then the resting row, then "Projects" and the project headers with only the author's own cards. `j` / `k`, Cmd+] / Cmd+[, and Go to agent N walk Lead, workers, resting Lead, then project cards, never landing on a header. With no Lead anywhere neither label shows.
- [ ] Resting row: after Stop (below) or a relaunch, the project shows the row with the project name, "<CLI> · Lead", no signal, timer, or diff stat, and `↵ resume` while selected with the cards focused. Selecting it shows "<project> Lead is not running" and `↵ resume` in the terminal area. Reduce transparency, glass, light, and dark all read.
- [ ] Resume after relaunch per CLI: have a conversation (a fact only the Lead was told), quit Shika, open it again. The row rests; Enter (then separately a click on the row, a click on the terminal area, and Cmd+L) starts the same CLI with no picker, selects the new Lead, focuses its terminal, and the Lead remembers the fact. Claude Code, Codex, Cursor CLI, and Pi. Resume also works after a Stop.
- [ ] Saved CLI unavailable: remove it from PATH or turn it off in Settings. Resuming opens the Lead picker for that project with a toast. Choosing another CLI starts a new conversation; the old one is not continued.
- [ ] Codex id capture: an idle Codex Lead is never polled (no reads before its first message). Start a Codex Lead, quit before the first message and relaunch (it starts fresh). Start again, send one message, wait up to about 5 seconds, quit, relaunch, resume: Codex continues that conversation. Confirm `projects.json` gains the `sessionId` after the first message and that no polling continues once it is found.
- [ ] Resume fallback: edit `projects.json` so the project's Lead `sessionId` is a valid-looking id the CLI no longer has (Claude Code and Pi) or make a CLI refuse `--resume`; resume. The Lead shows a toast "Could not resume the Lead's conversation. Started a new one.", ends up running once in a new conversation, and does not loop. A CLI that resumes normally and is exited by hand after a minute does not restart. Also: make a CLI whose conversation still exists exit at once (a fake `claude` that exits 1 while the transcript file is present): the Lead's card goes, the row rests, `sessionId` is kept, the toast reads "The Lead's CLI exited right after resuming. Select it to try again, or Forget it to start a new conversation.", and no fresh Lead starts. During the automatic fresh restart, with Settings open and the cards list focused, the dialog stays open and focus does not move.
- [ ] Restart summary: start a Lead, have it start two workers, quit with the workers running, relaunch, resume. Once the CLI is at its prompt and the author is not typing, one `[shika]` line names both branches ("worktree kept"), the Lead turns Working and tells the author briefly. Quit and resume again: no second line for the same workers. Repeat with a local change in the Lead's worktree (the line says the checkout was not moved), with the author typing in the Lead's terminal (the line waits), and with a failing refresh. A plain relaunch with nothing lost types nothing.
- [ ] Stop: Cmd+Shift+W, the card menu Close task, and Agent > Close task on a live Lead open "Stop the Lead?" with Cancel `esc`, Forget, and Stop `↵`; the Lead working or Asking adds "The agent is still working." Enter stops it: the card fades, the row rests in the same place with the selection, workers become ordinary cards of the project, the worktree and record stay (`ls .worktrees/shika-lead`, `projects.json`), and resume works.
- [ ] Forget: from the Stop dialog (`f` or the button) and on a resting Lead (Cmd+Shift+W, then Enter; and right-click, "Forget Lead ⌘⇧W"): the Forget dialog states the worktree and link are deleted; with an edit in the Lead's worktree it adds the uncommitted-changes line, with a commit made in it that no branch holds it adds "Its worktree has commits that are on no branch, which will be lost.", and a working Lead keeps "The agent is still working." on the Forget step. If the worktree gains an edit while the Forget dialog is open, Enter reopens the dialog with the new line instead of failing, and the Lead's card is already gone. A Lead commit on no branch is not lost by a restart: the next start leaves the checkout where it is and the Lead is told. Replacing `.worktrees/shika-lead` with a symlink to a task worktree: Forget and Resume never touch the task, and a start fails with the invalid-worktree error. Forget removes `.worktrees/shika-lead`, the journal entry, and `lead` from `projects.json`; the row disappears and the next Cmd+L opens the picker. Cancel at either step changes nothing and restores focus.
- [ ] Rename task is not offered for a Lead (menu item disabled, Cmd+Shift+R does nothing), live or resting.

### Lead memory

Not yet run. Disposable repository and `--data-dir`; the notes file is `<data dir>/leads/<project id>/memory.json`.

- [ ] Round trip: from a Lead, `shika remember Use pnpm, not npm` prints `remembered 1`; `shika memory` prints `1. Use pnpm, not npm`; `shika remember` of a second note then `shika forget 1` prints `forgot 1` and the second note is now `1.`; `shika forget 9` prints `refused: No note 9. There is 1 note.` and exits 1; `--json` output parses. The file is plain JSON and holds the notes.
- [ ] Limits: a 1,001 character note and an empty note are refused with the reason; filling the 16,000 bytes then remembering prints `refused: Memory is full (16,000 bytes). Forget a note first.`. A corrupt `memory.json` makes `shika memory` and `remember` fail with an error naming the file, leaves it untouched, and does not stop a Lead from starting.
- [ ] Notes in a fresh conversation per CLI: with two notes saved, Stop and then Forget the Lead, start a new one in Claude Code, Codex, Pi, and Cursor CLI. Each knows the notes without being told (ask what the project conventions are); a Cursor Lead gets them through its first `shika memory` call. A resumed Lead (Stop, then resume) still has them, including a note added during that conversation.
- [ ] Notes after Forget: the Forget dialog says "Its memory notes stay for the next Lead."; after Forget and a new Lead, `shika memory` still lists them. Starting the project's Lead in another CLI keeps them. Removing the project deletes `leads/<project id>/`.
- [ ] A worker's `shika remember` or `shika memory` is refused with `Workers can only run shika report.`.

## Switch agent

See [docs/agent-switch.md](docs/agent-switch.md). Unit tests cover the core switch (same worktree, unchanged branch, surviving shell, failed start, Lead refusal, worker control env), an empty prompt that starts the CLI with no positional argument and does not submit a turn, a prompt that is a submission, and naming only for a task still on its draft branch. They do not mark the native dialog, menu, or shortcut passed.

- [ ] From a Ready, Waiting, or exited ordinary task, Agent > Switch agent… and Cmd+Shift+A open the dialog. The prompt field starts empty, with no review sentence. Both do nothing while a dialog is open, while the app is busy, while the agent is Working or Asking, while setup is running, and while publishing.
- [ ] Escape cancels and restores focus. The original agent process is still running.
- [ ] Confirm with an empty prompt switches to another CLI in the same worktree and the card stays Waiting until you type. Confirm with a prompt switches and the card shows Working. A fresh process of the same CLI works too. The branch name, display name, commits, and uncommitted files stay. The agent tab label is the new preset. Focus is the new terminal.
- [ ] A failed start leaves the original process running and shows the error in the dialog.
- [ ] Unsent text in the agent terminal refuses the switch. Unsent text in a shell tab does not. Shell tabs are still there after a switch.
- [ ] The Lead card refuses with "The Lead cannot switch agent." A worker the Lead started can switch, stays marked from that Lead, and `shika report` still works in the new agent. The prompt does not include the new-task report footer.
- [ ] A named task keeps its branch and display name: the switch prompt, a line typed after an empty switch, and the new CLI's own session title rename nothing. A branch already on a remote stays.
- [ ] A task still on `shika-draft-<id>` (New, then Switch agent before typing anything) reads "New <new CLI>", and is named as after New: from the switch prompt, or from the first line typed after an empty switch, then once from the new CLI's session title.
- [ ] Switching from a Waiting card posts no Ready notification, shows no green dot, and does not ring the Lead for a worker.
- [ ] Diff stat and the Changes panel still compare against the base the task started from.

## Token usage

See [docs/token-usage.md](docs/token-usage.md). PR #69 review replaced summary-only collection with an incremental, paced background worker and transactional recovery. Automated results do not mark native checks passed.

Automated evidence (2026-10-12): isolated fixtures cover absent Claude cost-state, thinking/cache subsets, repeated/final messages, multiple sessions/subagents, partial records and retries, malformed counters, atomic rollback of counters and offsets, store-corruption rollback, file replacement/same-length rewrites/empty truncation, finite opened-file snapshots, schema migration/future-version refusal, repaired registrations, unsafe-entry isolation, FIFO/symlink/oversized metadata rejection, relative config roots, idle-worker shutdown, restart recovery after worktree removal, Codex descendants in another cwd, copied/fork receipts, locked DB timeout, missing child files, visible legacy-format gaps, 2MB streamed content, 20,000 coalesced wakeups, read-only week reports across New Year, and preserved legacy JSON imports. An injected fake-CLI/Core/PTy test verifies registration before spawn, successful Close while the usage database is locked, collection after worktree removal, and late-write recovery after relaunch without restoring sessions. Final validation: `cargo test --workspace` passed (520 passed, 1 existing ignored); `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed. Native latency and real-account coverage remain unverified.

Provider-format smoke evidence (2026-10-12): Claude Code 2.1.296 in print mode, with disposable HOME/config/repo and a synthetic local Anthropic SSE server, persisted an assistant ID plus input 11, output 7, cache read 3, cache creation 2. Codex 0.161.0 in exec mode, with disposable HOME/CODEX_HOME/repo and a synthetic local Responses SSE server, persisted `token_usage_record` with a response ID, thread ID, and total 18 (input 11/output 7; cached/reasoning subsets not extra). Neither used personal configuration or a paid model request. These verify persisted metadata, not interactive thread ownership, real-account coverage, or native UI acceptance.

Follow-up validation (2026-10-12): `cargo test --workspace` passed (546 passed, 1 existing ignored); formatting, strict workspace Clippy, and license-notice check passed. Added regression evidence covers a held scheduler lock with nonblocking PTY notification, actual wakeup coalescing, live priority/fairness among 1,000 historical jobs, bounded registry enumeration, a fresh notification racing the last retry/EOF, idle-state publication, growing/partial rewrites, checkpoint sample bounds, known rollouts during index outages, symlinked config directories with final-file symlink rejection, compressed replay/dedup/corruption, decoder-slot reclamation without revisiting deleted sources, known Claude children after parent removal, and recorded local dates across offset/week boundaries with fallback. Receipt counts and offsets remain transactional; no real-provider GUI coverage is inferred.

Core/PTy performance evidence (2026-10-12, arm64 Mac16,8): the opt-in `usage_performance` example used disposable process/config/git/app data, a stand-in CLI, 33 historical sources including one 16MiB JSON record, an 8MiB terminal burst, and 200 echo round trips. On the integrated run, disabled/enabled collection had echo p95 0.130/0.119ms, p99 0.141/0.158ms, throughput 127.3/173.4MiB/s, and peak process RSS 2.80/5.05MiB. All 258 expected tokens were retained; paced historical collection finished at 57.6s and the worker settled at 80.1s. Enabled idle process CPU was 0.000029s over three seconds after three consecutive metadata-idle observations. The initial PR baseline also captured all 258 tokens (46.8s, settled 81.0s). These are descriptive single runs on a busy development host with different load averages, not comparative performance guarantees, native input/render/notification latency, or direct OS wakeup counts.

- [x] Limited native smoke (2026-10-12): a unique ad hoc bundle identifier and explicit disposable data directory, with no projects/live provider sessions, opened View > Usage in the dark theme. Seeded Claude 11,000/Codex 5,000 totals appeared for this week and Monday Oct 12; Escape dismissed. Reopening after adding a healthy empty source registration kept the totals visible without a false pending warning. The isolated app quit successfully. This does not establish terminal focus restoration, every theme/window size, stale-read fencing, or real-account collection.

Dashboard validation (2026-10-13): replaced the weekly list with provider/combined summaries and a 52-column Monday-first calendar. Automated coverage adds contiguous week/day grids across leap days and New Year, future-cell exclusion, per-provider weekly/range totals, zero days, exact intensity boundaries and overflow, compact-number rounding, filter selection/rescaling, legacy/import parity, saved collection gaps, and a bounded SQLite index plan that needs neither receipts nor file checkpoints. Final production-source validation passed: `cargo test --workspace` (554 passed, 1 existing ignored), `cargo build -p shika`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.

- [x] Limited dashboard native fixture (2026-10-13): disposable synthetic daily totals and unique signed bundle IDs, with a hard-coded disposable data path in the temporary fixture. Inspected Shika Dark, Shika Light and Catppuccin Mocha at 960x600; month labels stay on one line, weekdays start Monday, future days are blank, and neutral intensity steps/legend follow each theme. Weekly Claude/Codex totals 2,180,000/500,000 display as 2.2M/500K; range totals 68,400,000/34,700,000 display as 68.4M/34.7M and Combined 103.1M. Clicks selected Claude Code/Codex, highlighted their totals, and changed the heatmap/maximum. Light and catalog fixtures retained totals with a synthetic collection gap. The final 10%-top layout kept the complete warning and Close button visible at minimum size. A temporary auto-open hook supported screenshot checks; all hooks were removed before final validation. No live-provider session was part of this fixture.
- [x] PR #71 review automation: 555 workspace tests passed (one existing ignored), formatting, strict Clippy and `cargo build -p shika` passed. Regression tests keep SQLite and legacy weekly totals/days aligned with the calendar's through-today cutoff and check all grid cache color/filter inputs. An isolated headless GPUI test in a scratch workspace (no Core or app/provider data access) instrumented the calendar render count: 100 unrelated parent redraws left it at 1; filter/theme changes and injected hover/unhover invalidated it, and subsequent unrelated redraws reused it again. Test-support and render counters exist only in that scratch fixture, not production. This establishes cache reuse/invalidation, not native input translation, frame latency, CPU/RSS or real-provider acceptance.
- [ ] Dashboard native keyboard/hover/focus acceptance: verify View > Usage from cards and a live disposable terminal, h/l and Left/Right (including clamped endpoints), hover exact zero/nonzero date/provider/total details in every filter, Escape and Close focus restoration, reopen resets All, stale-read fencing, empty/unreadable data and no live refresh. Native automation did not establish these checks. The loading copy was observed, but this does not prove slow-store responsiveness.

Isolation incident during that fixture: the initial test bundle was relaunched by native automation without `--data-dir`, and displayed normal project/leftover metadata. That instance was stopped before further actions. Subsequent fixture binaries hard-coded disposable Core data and used new bundle IDs/paths; the initial launch is not claimed as isolated acceptance. Retain the existing guard against any scratch-bundle fallback to normal data.

Dashboard redesign and shortcut (2026-10-15): the calendar now follows GitHub's contribution graph (12px radius-3 squares on a 3px gap, no resting border, 28px Mon/Wed/Fri gutter, Less/More legend with the busiest day beside the date range, tooltip in the app's KeyTip colors), and the dialog is 848px so every row shares the calendar's edges. `Cmd+Shift+U` (Settings > Keyboard "Show or hide usage") opens and closes it. Automated: shortcut defaults/conflicts/rebinding/clearing, defaults free of fixed chords, grid cache inputs, the 848px width at the 960px minimum, and the intensity ramp in every catalog theme. `cargo test --workspace` (640 passed, 1 existing ignored), `cargo build -p shika`, `cargo fmt --all -- --check`, and strict Clippy passed. Not visually inspected: screen capture was unavailable in the worker environment.

- [ ] Native look of the redesigned calendar in Shika Light, Shika Dark, glass and a derived theme at 960x600: square spacing, month and weekday label alignment, empty-level visibility without a border, hover outline, legend alignment with the calendar's right edge, and the last month label not clipped.
- [ ] `Cmd+Shift+U` opens Usage from cards and from a focused terminal, closes it and restores that focus, shows next to View > Usage, does nothing under Settings, the picker or another dialog, and follows a new chord after Settings > Keyboard rebinds it.
- [ ] View > Usage opens while cards or a terminal have focus, shows loading/saved totals, and Close/Escape restores opening focus. Close/reopen while a snapshot read is pending cannot apply the previous dialog's result. Check light/dark and derived themes, narrow windows, and scrolling.
Settings > Usage with Week / Month / Year (2026-10-16): the dashboard moved from a View-menu-only dialog into a fifth Settings section, so it is one click from the gear. `Cmd+Shift+U` and View > Usage open Settings on Usage, switch an open Settings to it, and close it when Usage shows. Settings is 920px wide in every section, so switching sections never resizes it. Combined now comes first, and the provider totals are the chart's filter, so their order is the filter order. Week and Month draw daily bars; Year keeps the heatmap, now 10px squares (radius 2, 13px pitch, 24px gutter) to fit beside the section list. Automated: core week/month slots across leap days and New Year, this-month totals excluding the previous month, range totals/spans/busiest day, bar scaling and minimum height, filter labels and order, chart cache inputs including range, the 920px width at the 960px minimum, and Settings section wrapping. `cargo test --workspace` (641 passed, 1 existing ignored; one run hit the existing flaky `installing_the_command_replaces_a_stale_link` symlink test, which passed on every rerun), `cargo build -p shika`, `cargo fmt --all`, and strict Clippy passed. An isolated bundle (unique bundle id, disposable `--data-dir`, synthetic `usage.sqlite`) launched, but synthetic keystrokes and screen capture were refused in that environment, so nothing below was observed.

- [ ] Settings > Usage native look in Shika Light, Shika Dark, glass and a derived theme at 960x600: the fixed 920px width with no resize between sections, Appearance/Keyboard/Agents/Projects rows at that width, the range segment beside the fact, Week bars (40px) and Month bars (14px) with their labels, the Year heatmap at 10px, the caption row keeping its height when the legend appears, and hover on bars and squares.
- [ ] Settings scrollbar (2026-10-16, after a native report that the Appearance sound row sat hidden below the fold with no cue): Settings is now 580 tall and its rows get a thumb only when they overflow. At 960x600, check the thumb appears on Appearance and Keyboard, is absent on short sections, follows wheel and `j`/`k` scrolling, drags without selecting the row underneath, jumps on a strip press, and highlights on hover.
- [ ] `Cmd+Shift+U` from cards and from a focused terminal opens Settings on Usage; again closes it and restores that focus; from another Settings section it switches to Usage; it does nothing under the picker or another dialog, while typing a Settings value, or while recording a shortcut. `[` `]` and clicks reach Usage, `w` `m` `y` and `h` `l` work there, and reopening Settings resets Week and Combined. Close/reopen while a snapshot read is pending cannot apply the previous Settings' result.

- [ ] In isolated real-provider interactive sessions, tokens update after turns without exiting Claude or Codex. Repeated/opened dialogs do not recount. Subagents are included once; Cursor/Pi and shell tabs do not register sources. Weekly totals equal shown days. No dollar amount is shown.
- [ ] Close, Switch agent (including an exited CLI), and quit/relaunch preserve already-persisted final usage, without restoring live sessions or changing leftovers. Test a late write and a temporarily locked/unreadable source; counts catch up and the pending warning clears after recovery.
- [ ] Large/backlogged provider files do not delay typing, scrolling, selection, New, or Close. Measure native latency/CPU/idle wakeups using isolated data; confirm the worker sleeps after its bounded settling burst. One huge record can exceed the normal quantum and must not be allocated as conversation content.
- [ ] A missing/malformed/legacy-only record shows a collection gap, not fabricated zero consumption. Provider data never persisted or deleted before collection remains an explicit reliability limit.

## Claude Code Lead chat (2026-10-16)

Implementation evidence, not full native acceptance: installed Claude Code 2.1.302 was run with disposable CLI config/repositories against a local synthetic Messages server. No authenticated provider request or paid model usage occurred. Sanitized two-turn/tool and question streams are versioned under `crates/shika-core/tests/fixtures/`; the additional thinking/subagent/partial fixture is hand-written from the documented envelope. Unit tests cover final-only extraction, UUID/block identity, status/clock/notification mapping, transactional history, recovery, paging/index rebuilding, corruption preservation, interrupt/restart and Forget preserving memory.

An ad hoc signed isolated bundle with a unique identifier and a launcher hard-coded to a disposable `--data-dir`, repository and Claude config was opened with `open -n`. Its own window was checked before input. Observed: author bubbles, only the final Lead response after a real CLI Bash tool called the isolated `shika tasks`, bold text, fenced bash, an underlined link, a native `AskUserQuestion` choice and answer returning to chat, Stop retaining the visible history, quit/relaunch retaining history, a subsequent send through the same saved conversation, local formatted time separators, and Shika Dark/Light surfaces. All model responses in that smoke run were synthetic. The original app/data were not used or modified. These observations do not establish authenticated recall, compaction, every theme, all worker flows, or complete accessibility/input behavior.

Automated validation on this implementation: `cargo test --workspace` passed (652 tests, one existing ignored test); `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, and `cargo build -p shika` passed. One earlier workspace run hit the existing concurrent command-symlink test; its isolated rerun and the final full suite passed without changing that code. The final rebuilt isolated bundle also reopened its saved history and completed another synthetic turn.

Post-adapter smoke (2026-11-21, `17a57d3`, Claude Code 2.1.311): rebuilt the debug app and opened an ad hoc signed copy with a unique bundle ID, a launcher pinned to disposable app data, HOME and Claude config, and a disposable repo with a local bare remote. The installed CLI used a loopback synthetic Messages endpoint and a fake key. No real account requests or normal app data were used. Input was sent only while the isolated window was frontmost.

- Fresh chat waited for input. A real Bash tool ran the isolated `shika tasks` and returned `No tasks.` Only the final Markdown reply reached chat history; bold text, fenced code, an underlined link and a local time separator were visible. The narration was absent from all SQLite records.
- The native question dialog showed both choices with descriptions. `2` and Enter returned `Blue` to Claude; Escape on a second question returned cancellation.
- The Stop generating button interrupted a running `sleep 90`. Both the tool and its Claude parent exited, earlier history stayed, and exactly one `Reply stopped` row was written with no partial reply. Escape as a Stop shortcut was not confirmed; the first attempt did not stop the tool, and the retry was inconclusive under changing focus.
- Quit and relaunch kept the history. Clicking the resting Lead resumed the same saved id; the loopback endpoint verified the original codeword was in the resumed request. Examined the chat in Shika Dark and Shika Light. No fixture Claude or tool process remained after confirmed quit. The test bundle lacked notification permission, so banner delivery was not verified.

Remaining native acceptance checks (leave unchecked until performed):

- [ ] Authenticated Claude fresh/two-turn/Stop/resume recall, unchanged guide plus current memory, exact saved-id migration with empty Shika history, and compaction without an intermediate-text leak.
- [ ] Stop generating/Escape during thinking, Bash and `shika wait`; bounded reaping, no partial bubble, same-id next send, started workers unaffected, drafts retained and no automatic retry.
- [ ] Refused/missing resume: existing off-thread existence check, one fresh fallback and toast only when missing; existing/unknown ids rest with the current retry-or-Forget toast and conditional focus restoration.
- [ ] Hidden chat drains while a worker terminal is selected; `new`, `wait`, worker reports/late updates, doorbell batching/draft quiet gate, disconnected waits, restart summary and report accounting remain correct.
- [ ] Lead-requested worker Close: author's existing dialog, actual approval/cancel/error reply to the blocked tool, composer/draft/scroll restored, no focus reclamation after the Lead stops. Lead-requested PR: no dialog, the chat shows "Opening a PR for {task}..." then the Lead's reply with the full URL; the composer keeps focus and any draft.
- [ ] Question multi-select, multiple questions, free text, cancellation, queued arrival beneath another overlay, and unknown required interaction staying blocked without an automatic answer.
- [ ] All catalog light/dark themes, solid/sidebar frost/full frost, Reduce transparency/motion, selection/caret/placeholder/link/code contrast, and no duplicate translucent fill.
- [ ] 960x600, column hidden/resized, long prose/unbroken strings, huge code with horizontal scrolling, six-line composer/internal scrolling, and no page-level horizontal scroll.
- [ ] Keyboard-only Tab/Shift+Tab through transcript/links, composer, Send/Stop, New messages and header; Ctrl+Q, agent navigation, overlay restoration and Lead-disabled tab/publishing actions.
- [ ] IME marked text and Enter/Escape priority, grapheme/word navigation, multiline paste, selection across blocks/messages, copy, undo/redo, and screen-reader role/time/delivery/completion announcements.
- [ ] Long paged lifetime history: stable visible message/offset through new results, height changes and older-page loads; New messages returns to latest without animation; Seen remains focus/dwell based when reading older messages.
- [ ] Forced crash, unknown delivery, transcript write/commit failure and Retry save/message: preserve data and draft/recoverability, no prompt replay, correct interrupted marker, no hidden content anywhere in SQLite.
- [ ] A turn the CLI starts itself (2026-10-17 fix): a Lead that runs `shika wait` in the background and settles, then replies when the wait returns, shows that reply as a Lead bubble with no author bubble, goes Working then Ready, posts one notification, and keeps it after relaunch. Covered by core tests and a recorded fixture only.
- [ ] Native Forget deletes Shika chat and saved conversation binding while memory remains; project removal removes its chat; non-Claude Leads and all workers remain unchanged real terminals.

## Codex Lead chat (2026-11-20)

Implementation evidence: installed codex-cli 0.162.1 `codex app-server` was recorded with a disposable `CODEX_HOME` and repository against a local synthetic Responses server (`crates/shika-core/tests/fixtures/codex-0.162.1-*`). Decoder tests replay every recording frame by frame; core integration tests drive a fake `codex` through the real actor (`tests::lead_chat_codex`). `cargo test --workspace` passed except the known machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`; strict workspace Clippy and `cargo fmt --check` passed.

Native acceptance run, 2026-11-20: a debug bundle opened with `open -n target/debug/Shika.app --args --data-dir <disposable>`, a disposable repository with a local bare remote, the author's real Codex login (small runs, Decision 6), synthetic keys only after confirming Shika's own window was frontmost, state read from the disposable data directory, the thread's rollout read only, and screenshots. Normal app data was not used. It found three defects, fixed before the gate opened and rechecked in the same run: chat CLIs inherited the app's blocked SIGINT and SIGTERM, so Stop generating mid-tool waited for SIGKILL and left the command running (orphaned `sleep`); quitting after such a stop added a second "Reply stopped" row; and toasts were never drawn over a chat, so the refused-resume toast did not show.

- [x] Fresh Lead from the resting row with Cmd+L, no picker; a message whose reply followed a real `exec_command` tool showed only the `final_answer` text; the commentary ("I'll read calc.py ...") was in the rollout and nowhere in `history.sqlite`.
- [x] Native question (`request_user_input`): the dialog showed header, question and two options with descriptions; `2` and Enter answered `{"preferred_color": {"answers": ["Blue"]}}` and the Lead replied with it; Escape cancelled and Codex received `{"answers": {}}`; the card showed Asking with "Waiting for your decision" meanwhile.
- [x] Stop generating during `sleep` in a foreground tool: "Reply stopped", app-server and `sleep` gone at once (after the signal fix), the worker's own `codex` PTY kept running; the next delivery resumed the thread in a new process.
- [x] Stop Lead (`⌘⇧W`, Yes): no `codex app-server` left, the worker became the author's task, the resting row kept the history. Quit and relaunch kept the history; Cmd+L resumed the same thread id and the Lead recalled a codeword from the first turn.
- [x] `shika remember` changed memory; the next resume sent one `thread/inject_items` developer message with the note before any turn, and the fingerprint in `metadata` changed. A resume with unchanged instructions sent none.
- [x] Doorbell: the Lead started a `codex` worker with `shika new` and ended its turn; when the worker settled, the chat showed "Reply with OK is ready to check", the `[shika] Workers changed` line went as a `shika_event` turn, and the Lead ran `shika wait`. Seen twice.
- [x] Refused resume, missing: a planted thread id whose rollout existed when the Lead was chosen and was removed as app-server started (a disposable `CODEX_HOME` via `open --env`) was refused with `-32600 "no rollout found"`; Shika started fresh once with "Could not resume the Lead's conversation. Started a new one." drawn over the chat, and "A new Lead conversation started" in the history. The turn that followed failed visibly with "Codex could not complete the reply. ..." because that home had no login.
- [x] Refused resume, kept: the same planted id with its unreadable rollout left in place was refused; the Lead rested with "The Lead's CLI exited right after resuming. Select it to try again, or Forget it to start a new conversation." over the chat.
- [x] Forget (`⌘⇧W`, `f`, Yes): `leads/<project>/chat/` deleted, `memory.json` kept with its note, `projects.json` has no `lead`.
- [x] Shika Dark and Shika Light (set in the disposable `settings.json`): author and Lead bubbles, event rows, time separators, composer and the Leads card legible in screenshots of both; the question and Stop dialogs were seen in Dark, the Forget dialog and toasts in Light.
- [x] Restart summary: after a quit with a worker running, the relaunched Lead got the `[shika] Shika restarted ...` line as a Shika turn with the "Shika restarted. Worker worktrees were kept." row, and replied in chat.
- [x] No `codex app-server`, worker `codex` or tool process after each quit (`pgrep`), including quit with a live Lead, after Stop generating, and after Stop Lead.
- [ ] Authenticated compaction without an intermediate-text leak; a long Lead lifetime with many resumes.
- [ ] Stop generating during thinking and during a blocking `shika wait` (only a foreground `sleep` was stopped); a stop before Codex names the turn (SIGTERM path).
- [ ] Question with several questions, free text (`isOther`), arrival beneath another overlay, and an `isSecret` request staying blocked.
- [ ] Hidden chat drains while a worker terminal is selected; worker reports and late updates, doorbell batching and the draft quiet gate, disconnected waits, report accounting.
- [ ] Lead-requested worker Close and PR through a Codex chat Lead.
- [ ] Usage dashboard counting the Lead's thread (the source was registered by thread id; totals were not read); subscription limits from the Lead's rollouts.
- [ ] Every catalog theme, frost modes, Reduce transparency/motion; 960x600, column hidden or resized, long prose and huge code; keyboard-only and screen reader paths; IME; long paged history, as in the Claude checklist above.
- [ ] A turn Codex starts itself (only goals, which are disabled; covered by a recorded fixture and core tests only).
- [ ] Forced crash and unknown delivery recovery with a Codex child.

## Pi Lead chat (2026-11-20)

Implementation evidence: installed Pi 1.4.0 `pi --mode rpc` was recorded with a disposable `HOME`, `PI_CODING_AGENT_DIR` and repository against a local synthetic OpenAI-compatible provider (`crates/shika-core/tests/fixtures/pi-1.4.0-*`), including Shika's own `pi-lead.ts` question tool. Decoder tests replay every recording frame by frame; core integration tests drive a fake `pi` through the real actor (`tests::lead_chat_pi`). `cargo test --workspace --no-fail-fast` passed except the known machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`; strict workspace Clippy and `cargo fmt` passed.

Native acceptance run, 2026-11-20: a debug bundle opened with `open -n target/debug/Shika.app --args --data-dir <disposable>`, a disposable repository with a local bare remote, the author's real Pi login and default model (small runs, Decision 6), Pi's default session folder for the disposable worktree paths (deleted afterwards), synthetic keys only after confirming Shika's own window was frontmost (one burst was refused when another app came to the front, and focus was taken back only after 20 seconds without input), state read from the disposable data directory and the Lead's Pi session file, read only, and screenshots. Normal app data was not used. It found one defect, fixed before the gate opened and rechecked in the same run: Pi never refuses a saved `--session-id` it cannot load; it starts an empty session under that id, so a resumed chat Lead would have lost its context with no toast. A resume whose `get_state` reports `messageCount: 0` is now refused ("Pi could not resume this conversation").

- [x] Terminal-era migration: a Pi Lead started as a terminal by the build before the switch got one message with a codeword and no tool; after the switch the resting row opened the chat view, Enter resumed it in chat with empty visible history and no import, prompt or notice (only the `context` row in `history.sqlite`), and the next message recalled the codeword in the same session file.
- [x] Final-only reply after real tools: a `read` of `calc.py`, and a `bash` `wc -l` turn whose narration ("I will count the lines in `calc.py`.") is in Pi's session as a `toolUse` message and nowhere in `history.sqlite`, which holds only "6 lines.".
- [x] Native question through `shika_ask_author` (asked for by name): the dialog showed the header, question and two options with descriptions, and the card showed Asking with "Waiting for your decision"; `2` and Enter reached Pi as "Answer: Blue" and the Lead replied "Blue."; Escape cancelled and Pi got "The author cancelled the question without answering."; answered again with `1` in Shika Light.
- [x] Stop generating during a foreground `sleep 90`: "Reply stopped", `sleep` gone at once, the Lead's `pi` process kept (same pid), the worker's `pi` PTY untouched.
- [x] Stop Lead (`⌘⇧W`, Yes): no Lead `pi` left, the worker became the author's card, the resting row kept the history. Quit with the worker running and relaunch kept the history; the restart summary went as a Shika turn with "Shika restarted. Worker worktrees were kept." and the Lead replied in chat; the next message continued the same session id and file, recalled a choice from before the quit, and named a memory note written while the Lead rested.
- [x] Doorbell: the Lead started a `pi` worker with `shika new` and ended its turn; when the worker reported, the chat showed "Confirm No Changes Requested is ready to check", the `[shika] Workers changed` line went as a `shika_event` turn, and the Lead ran `shika wait --timeout 1`, `shika diff --stat` and `shika tasks`, then replied.
- [x] Refused resume, kept: the saved session file made unreadable before Enter; Pi started empty, Shika refused ("Pi could not resume this conversation"), kept the id, wrote no new session file, and rested with "The Lead's CLI exited right after resuming. Select it to try again, or Forget it to start a new conversation." drawn over the chat.
- [x] Refused resume, missing: the file present when the Lead was chosen and moved away as `pi` started; refused, then one fresh start with "Could not resume the Lead's conversation. Started a new one." over the chat and "A new Lead conversation started" in history; the old id was cleared and the new one saved at its first message.
- [x] Forget (`⌘⇧W`, `f`, Yes): `leads/<project>/chat/` deleted, `memory.json` kept with its note, `projects.json` has no `lead`, no `pi` left.
- [x] Shika Dark and Shika Light (set in the disposable `settings.json`): author and Lead bubbles, event rows, the question dialog, the composer and the Leads card legible in screenshots of both; the Forget dialog was seen in Light and both refused-resume toasts in Dark.
- [x] No Lead or worker `pi`, and no tool process, after each quit (with a live Lead, with a worker running, after Stop Lead, after Forget), checked by parent pid and by cwd in the fixture: Pi names its process `pi`, so `pgrep -fl 'pi --mode rpc'` matches nothing.
- [ ] `shika_ask_author` with several questions, `multiSelect`, free text, arrival beneath another overlay; dialogs from other extensions (`select`, `confirm`, `input`), including the author's own `ask_user_question` package, which the model may pick when not told which tool to use.
- [ ] Stop generating during thinking, with a dialog open (covered by a fixture and core tests), and before Pi answers the prompt (SIGTERM path).
- [ ] A turn an extension starts itself; a message starting with `/` taken by an extension command (`handled`); a busy refusal.
- [ ] Authenticated retries, compaction and overflow recovery without an intermediate-text leak; a long Lead lifetime with many resumes.
- [ ] Hidden chat drains while a worker terminal is selected; worker reports and late updates, doorbell batching and the draft quiet gate, disconnected waits.
- [ ] Lead-requested worker Close and PR through a Pi chat Lead.
- [ ] Every catalog theme, frost modes, Reduce transparency/motion; 960x600, column hidden or resized, long prose and huge code; keyboard-only and screen reader paths; IME; long paged history.
- [ ] Forced crash and unknown delivery recovery with a Pi child; `PI_CODING_AGENT_SESSION_DIR` set (Shika then cannot find saved sessions; see lead-chat.md).

## Cursor CLI Lead chat (2026-11-20)

Implementation evidence: installed Cursor CLI 2026.11.19-f005e9d `agent ... acp` was recorded with the author's real login (Cursor has no local provider route, Decision 6), a disposable `CURSOR_CONFIG_DIR` and repository (`crates/shika-core/tests/fixtures/cursor-2026.11.19-*`). Decoder tests replay every recording frame by frame; core integration tests drive a fake `agent` through the real actor (`tests::lead_chat_cursor`). `cargo test --workspace --no-fail-fast` passed except the known machine-specific `path_env::tests::finder_launch_path_resolves_installed_clis`; strict workspace Clippy and `cargo fmt --check` passed.

Native acceptance run, 2026-11-20: a debug bundle opened with `open -n target/debug/Shika.app --args --data-dir <disposable>`, a disposable repository with a local bare remote, the author's real Cursor login and default model (small runs, Decision 6), synthetic keys only after 20 seconds without input and with Shika's own window brought to the front for each short burst, then handed back to the app that had it; Shika's window was captured on its own, and state read from the disposable data directory and a copy of the Lead's Cursor session store. Normal app data was not used. Cursor's session, chat and project folders for the disposable paths were deleted afterwards. It found two defects, fixed before the gate opened and rechecked in the same run: Cursor loads a session whose store it cannot read (`store.db` made unreadable) as an empty session with no error, so the resumed Lead answered "I don't have a number from earlier in this chat." with no toast (a load that replays nothing is now refused, keeping the id); and short Lead bubbles wrapped their last word ("NO TOOL" on two lines) because the bubble was sized to the fractional text width (now rounded up with a pixel to spare, for every chat CLI).

- [x] Terminal-era migration (Decision 2): a planted Lead record with a real terminal-era chat id (`agent create-chat`, then one `agent -p --resume` turn with a codeword) opened the chat view from the resting row; Enter tried `session/load`, Cursor answered not found, and Shika started fresh once with "Cursor CLI could not resume this conversation" and "A new Lead conversation started" in history. The next reply had no codeword and named the memory note planted beforehand, which reached it through the rule; after `session/new` the Lead worktree had no `.cursor` folder and a clean `git status`. The fresh-start toast "Could not resume the Lead's conversation. Started a new one." was seen over the chat on a later planted unknown id, in Light.
- [x] Fresh Lead from the Cmd+L picker (Cursor CLI, `3`, Enter) with no saved Lead, answering in chat.
- [x] Final-only reply after real tools: Cursor's store shows Glob, Read and Shell calls for "Read calc.py with a tool ..."; `history.sqlite` holds only the final two lines.
- [ ] Live questions: not exercisable. Asked to use its AskQuestion tool, the Lead replied "NO TOOL": Cursor 2026.11.19 still offers its model no question tool over ACP. The author approved keeping chat with prose questions; retest both answering and cancelling when a Cursor build exposes the tool over ACP.
- [x] Synthetic native question smoke (2026-11-21, `17a57d3`): a uniquely signed debug app with a launcher pinned to disposable data, HOME, and a fake `agent` on its login PATH opened the actual Shika dialog from a synthetic `cursor/ask_question` sent over stdio. The first dialog accepted one base and two checks across two questions. The wire log confirmed the response used the original request id and mapped the three labels to their option ids. Escape on the next dialog returned `{"outcome":{"outcome":"cancelled"}}` under its own request id. Both turns returned to chat with final replies; synthetic thought text was absent from SQLite. The fake child was gone after confirmed quit. No real Cursor binary, account or provider was used.
- [x] Doorbell: the Lead started a `cursor` worker with `shika new` and ended its turn; when the worker settled, the chat showed "OK is ready to check", the `[shika] Workers changed` line went as a `shika_event` turn, and the Lead ran `shika wait --timeout 30`, `shika diff` and `shika tasks`, then replied.
- [x] Stop generating (Escape) during a foreground `sleep 90`: "Reply stopped", `sleep` gone at once, the Lead's `agent acp` kept its pid, the worker's `agent` PTY untouched.
- [x] Stop Lead (`⌘⇧W`, Yes): no `agent acp` left, the worker became the author's card, the resting row kept the history. Cmd+L sent right after the Stop answer did nothing (the stop was still finishing); sent 4 seconds later it resumed.
- [x] A memory note added while the Lead rested, then quit with a worker running and relaunch: the resume sent the restart summary and the memory line in one Shika turn ("Shika restarted. Worker worktrees were kept.", "Shika sent the Lead its current memory notes."), same session id; the next message recalled `sleep 90` from before the quit and named the new note. A later stop and resume with unchanged memory sent no memory line.
- [x] Refused resume, kept: with the session's `store.db` unreadable, the fixed build refused the empty load, kept the id, and rested with "The Lead's CLI exited right after resuming. Select it to try again, or Forget it to start a new conversation." drawn over the chat. With the store readable again, the next resume answered "90", so the earlier context had survived.
- [x] Refused resume, missing: a planted unknown id was refused as not found, then one fresh start with its toast over the chat and "A new Lead conversation started" in history.
- [x] Forget (`⌘⇧W`, `f`, Yes; the dialog seen in Light): `leads/<project>/chat/` deleted, `memory.json` kept with both notes, `projects.json` has no `lead`, the Lead worktree removed, no `agent acp` left.
- [x] Shika Dark and Shika Light (set in the disposable `settings.json`): author and Lead bubbles, event rows, time separators, composer, the Leads card with Cursor's mark, toasts and the Forget dialog legible in screenshots.
- [x] No Lead `agent acp`, worker `agent` or tool process after each quit (with a live Lead, with a worker running, after Stop Lead, after Forget), checked with `pgrep -fl 'agent.*acp'` and by cwd in the fixture. One `index.js worker-server` with launchd as its parent was found: it came from the planting `agent -p` run, started before Shika, and was stopped by hand.
- [ ] Live questions (above), `cursor/create_plan`, and a permission request arriving despite `--force`.
- [ ] Stop generating during thinking and during a blocking `shika wait`; a stop before Cursor starts the turn.
- [ ] Hidden chat drains while a worker terminal is selected; worker reports and late updates, doorbell batching and the draft quiet gate, disconnected waits.
- [ ] Lead-requested worker Close and PR through a Cursor chat Lead.
- [ ] A Cursor older than 2026.11.19 refused with "A chat Lead needs Cursor CLI 2026.11.19 or later" (covered by a core test only).
- [ ] Authenticated compaction without an intermediate-text leak; a long Lead lifetime with many resumes and a long `session/load` replay.
- [ ] Every catalog theme, frost modes, Reduce transparency/motion; 960x600, column hidden or resized, long prose and huge code; keyboard-only and screen reader paths; IME; long paged history.
- [ ] Forced crash and unknown delivery recovery with a Cursor child.

## Pi session naming (2026-10-24)

Automated: bundled extension factory tests cover title validation, preservation of existing names across calls/reload, and unchanged lifecycle reporting; title reader and bounded delayed-title watch tests pass. Installed Pi's real extension loader successfully loads the bundled tool. Strict workspace Clippy and formatting pass. Workspace tests pass with `path_env::tests::finder_launch_path_resolves_installed_clis` skipped: the unfiltered run fails that environment-sensitive test because Claude resolves to `/opt/homebrew/bin/claude`.

Not yet verified with an authenticated model or native app:

- [ ] In an isolated app with a disposable repository, submit a screenshot-path-first request in Pi. Confirm the model calls `shika_name_session` early, Pi saves a descriptive title, and Shika updates the card and unpublished branch.
- [ ] Later turns and `/reload` preserve the title; manual Shika card names remain intact, and published branches never rename.
- [ ] A title set after two minutes but before ten is discovered; a skipped tool leaves the prompt fallback without an error.
- [ ] Pi outside Shika has no Shika naming tool or instructions; a fresh Shika Pi launch needs no user extension setup.

## Column sections and quiet title bar (2026-10-24)

Implemented; `cargo test -p shika` and clippy pass. The GUI checks below are not yet done.

- [ ] The title bar shows only the traffic lights, "Shika", and the column toggle beside it; dragging and double-click zoom still work on its empty space, and hiding the column moves the toggle to the terminal header.
- [ ] The Leads header ("Leads" and `+`) shows with no Lead at all. `+` opens the New Lead picker, or shows the project's Lead when it already has one; with no project it toasts "Add a project first."
- [ ] The Projects header shows the folder-plus (tooltip "Add project a") and `+` (tooltip "New agent ⌘N"); both `+` buttons line up with each project header's `+`.
- [ ] The footer has the gear (tooltip "Settings ⌘,") on the left and no Add project button. With leftovers, a column below 420px drops the key hints and nothing clips.
- [ ] `j`/`k` never stops on a section header; light, dark, glass, and a derived theme render the headers with existing tokens.
- [ ] The column opens at 30% of the window (420px at 1400px), keeps that share while the window resizes (never under 320 or over 800, terminal keeps 420), a drag sets a new share that survives a relaunch, and a double-click on the edge restores 30%.

## New agent worktree switch (2026-10-31)

Implemented the author-approved footer toggle: **Create worktree**, on for ordinary New, off for the checkout shortcut; both use the title **New agent**. Click label/track or Space changes location without launch. Off shows the checkout branch. Terminal in that mode is covered by the checkout terminal section below; this section's original exclusion no longer applies. Lead has no switch. The temporary HTML prototype was removed after approval.

Automated validation: 780 workspace tests passed with the existing environment-sensitive `path_env::tests::finder_launch_path_resolves_installed_clis` explicitly skipped (plus one existing ignored test). The unfiltered run reproduced its already-recorded Homebrew-versus-`.local/bin/claude` assertion. Strict workspace/all-targets Clippy, formatting, and diff checks passed. New regression tests cover selected-agent/project retention, removing a selected Terminal with zero/one/multiple agents, Lead refusal, and the shared title. These do not establish native visual or focus acceptance.

Pending native checks, with disposable repositories and isolated app data only:

- [ ] Click label and track, and Space, toggle without launching or moving focus; agent selection, Tab, numbers/Enter and Escape retain existing behavior. Closing/reopening resets the switch; Cmd+Shift+N defaults off and Cmd+N/`+` default on.
- [ ] Off shows the current branch or detached commit and still offers Terminal, including with no agents installed. A selected Terminal stays selected when the switch changes. Lead has no toggle and keeps its existing footer.
- [ ] Off launches in the checkout without setup/allocation, or focuses its existing checkout card; on follows existing fresh-worktree/setup behavior. Cancel writes no config and allocates nothing.
- [ ] Light, dark, a derived theme, opaque/glass, narrow windows and long branch names: footer switch/thumb/tooltip contrast, readable checkout fact, no clipping or focus changes.

## Checkout terminal (2026-11-01)

Terminal stays in New when Create worktree is off. It starts a login shell in the project folder, with no agent, setup, or worktree. One checkout card per project. Close stops the shell and leaves files alone.

Automated tests cover the shell's directory, naming isolation, the shared checkout slot, a refused non-checkout folder, idle close with no git writes, and Switch agent keeping the shell. Native acceptance is not done:

- [ ] With Create worktree off, Terminal is the last row, including when no agents are installed. Choosing it opens a login shell in the project folder. `pwd` is that folder. No agent starts, and the card shows no working signal.
- [ ] An existing checkout card is focused instead of a second one. Closing the shell leaves files in place, including a command that was still running. Quit does not restore the card.
- [ ] Switch agent keeps that shell as a Shell tab and starts the agent in the same folder.

## Checkout sessions (2026-10-26)

The [checkout-session app flow](docs/tasks-and-worktrees.md#checkout) is complete. After the automated and injected checks below, the author confirmed the pending native keyboard flow and real Ready notification checks on 2026-10-26. This confirmation is author-reported, not agent-observed. Automated validation: 747 workspace tests passed with the existing environment-sensitive `path_env::tests::finder_launch_path_resolves_installed_clis` explicitly skipped (plus one existing ignored test). The unfiltered run fails that test because Claude resolves to `/opt/homebrew/bin/claude`, not the test's expected `.local/bin/claude`. Formatting, strict workspace/all-targets Clippy, debug bundle build, and strict signature verification passed. New app tests cover checkout-first ordering, shortcut default/rebind/clear/conflict, picker titles, and coalesced branch reads/retry; core's item-1 tests cover git safety.

Limited native-window smoke evidence: a scratch-only source copy and uniquely signed bundle (`com.hieule.shika.checkout-smoke.eLZoVU`) were opened with `open -n`, a hard-coded disposable Core data directory, disposable HOME/login shell, two disposable repositories, and a fake Claude CLI that makes no provider requests. The isolated PID/window was checked before each injected event. A scratch-only file driver dispatched GPUI keystrokes through the actual window, not handler calls. It was never added to production sources. Observed in Shika Dark, Shika Light, and Catppuccin Frappe:

- Checkout picker title/footer, Tab between projects, Escape, Waiting startup in the repository root, first-prompt display naming and Ready.
- A second start focuses the existing terminal; Tab to a project with an existing checkout also focuses it without another card. Ordinary Cmd+N still creates a worktree; checkout cards coexist and sort first.
- Settings > Keyboard rebinding to Cmd+R removes Cmd+Shift+N; the replacement opens the checkout picker. The action is inert under the Stop dialog.
- No Create PR button or publishing overlay on Cmd+Shift+P. Independent shell creation, a shell-created untracked file, Ready diff stat, and Changes contents against HEAD.
- External branch and detached-HEAD labels refresh; the long checkout path yields to the short branch beside an open Changes panel.
- Rename (with explicit Cmd+A in the synthetic text driver) and Switch agent keep the checkout identity and existing shell tab.
- Active Close shows only "Stop the agent?" with Yes/No. Bare Enter, other plain letters, Cmd+D, and modified `y` do nothing; an immediate `y` inside the 300ms grace is ignored; a later `y` stops it (re-check: written before the Yes/No change). Escape restores terminal focus. Dirty idle Close has no dialog and preserves the file. Checkout-only starts/closes create no worktree folder or journal entry.

Evidence lives under `/private/tmp/shika-checkout-ui.eLZoVU/` (machine-local screenshots, state snapshots and flow log; not committed and may disappear). The scratch app was stopped. No normal app data, authenticated CLI configuration, or paid model request was used.

Native acceptance, not established by in-process GPUI injection:

- [x] Full item-2 keyboard flow in an uninstrumented built `.app`, including start, question, Ready, shell tab, file change/diff stat, and Working/idle Close: subsequently confirmed by the author. The agent's earlier session lacked Accessibility/event-posting permission.
- [x] Real-agent Ready notification flow: subsequently confirmed by the author. The earlier isolated bundle's notification permission was denied, so that earlier run established permission-denial handling only.

Additional native polish checks remain open:
- [ ] Confirm native picker cancellation restores the opening focus, initial Rename selection, the checkout tooltip, Asking Close, and long-branch/narrow-window/glass layouts.

## Terminal tasks

Implemented ordinary New > Terminal with generated names, normal approved preparation, a pinned interactive login shell, no agent capture/activity, and ordinary Changes/Create PR/safe Close. Switch agent keeps the original shell as an additional tab; Reopen can start a fresh Terminal with no installed agents. See [the contract](docs/terminal-tasks.md).

Automated validation: 763 workspace tests passed with the existing environment-sensitive `path_env::tests::finder_launch_path_resolves_installed_clis` explicitly skipped (plus one existing ignored test). The unfiltered run reproduced the already-recorded `/opt/homebrew/bin/claude` versus `.local/bin/claude` assertion above. Formatting, strict workspace/all-targets Clippy, debug bundling and strict signature verification passed. New tests cover picker scope/order and agent-free choice, shell-input capture isolation, generated-branch display, no-agent creation, naming/rename/diff/dirty Close, shell recovery without setup, shell preservation and failed switching, and preparation consent/order/failure preservation. Tests do not establish native acceptance.

Native checks still pending, using disposable repositories and isolated `--data-dir` only:

- [ ] New picker numbers, mouse and keyboard launch, no-installed/all-disabled agents, Escape/focus, project Tab, and setup onboarding cancel/skip/save/approval/retry for Terminal.
- [ ] Generated card name/branch, pinned Terminal tab, extra shell numbering/close, startup typeahead, hidden output draining, and no status/timer/notification after commands, manual CLI launch or shell exit.
- [ ] Rename, Changes refresh, Create PR, dirty/unpushed/branch-switch Close and cancellation, with no loss of running terminal programs on cancel.
- [ ] Switch agent with empty/nonempty prompt preserves the original terminal, programs, output and draft plus other shells; failed start leaves all unchanged. Draft naming begins only after explicit agent launch.
- [ ] Quit/relaunch/Reopen Terminal with no agent installed retains files/name/base, runs no setup, restores no old programs, and confirms only with `y` after the grace.
- [ ] Light, dark and a derived theme; opaque/glass, narrow windows and hidden column. No native GUI checks claimed for this change.
