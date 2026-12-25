# Player Notes archival record

**Lifecycle · Retired from active development on 2026-12-26 (UTC+8).** The [repository](https://github.com/unraveltao/Player-Notes) remains available for recovery. Start here when resuming work.

| Reference | Verified baseline |
| --- | --- |
| Last public build | [v0.2.0-preview.1](https://github.com/unraveltao/Player-Notes/releases/tag/v0.2.0-preview.1), released 2026-12-25, unsigned Windows x64 portable preview and [current-user NSIS installer](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/Player-Notes-v0.2.0-preview.1-windows-x64-setup.exe) |
| Product commit | [`1d7738afdb4a19f8a62da3aa8b78792b51d240e7`](https://github.com/unraveltao/Player-Notes/commit/1d7738afdb4a19f8a62da3aa8b78792b51d240e7) |
| Release verification | [Windows CI](https://github.com/unraveltao/Player-Notes/actions/runs/51799362477) · [Acceptance report](docs/STATUS.md) · [Release history](CHANGELOG.md) |

## Retirement decision

The owner paused development after shipping durable note capture and script access. The software remains usable. The owner retained GitHub, local working files and personal data. The handoff report was already published when the temporary planning workspace was cleared. The root archive was added after cleanup. A final packaging-only follow-up on 2026-12-26 added an unsigned NSIS installer using the exact previously released GUI and CLI binaries, with the product tag and original ZIP unchanged. No feature development resumed. See [installer packaging and final verification](docs/INSTALLER.md).

## What shipped and why

Player Notes helps a player look up opponents, compare pinned cards and record observations during a game. The tray opens a compact search bar. Hotkeys and a draggable orb keep capture accessible. A long-term summary holds the current assessment. Dated observations keep individual encounters separate. Editing a past observation preserves its identity and creation time.

- The React and TypeScript panel runs in Tauri 2 with WebView2. Rust manages native shortcuts, window placement and storage. The desktop program and `pn.exe` share the same SQLite store. See the [code map and build instructions](docs/DEVELOPMENT.md).
- Names are unique ignoring case. Stable IDs survive renames. The application persists drafts, pins and their order. A whole-library revision prevents stale overwrites, so even unrelated concurrent edits can conflict.
- The [early proposal](https://github.com/unraveltao/Player-Notes/pull/1) described human approval of proposed changes. The owner chose direct local [JSON CLI](docs/CLI.md) writes for lightweight automation. Any process able to run the CLI with access to the library can edit or delete data without confirmation.
- No hosted service, AI account or provider key is required. There is no built-in AI review, cloud sync or production MCP interface. The [original spike](P0-REPORT.md) documents an experimental health probe.

## Evidence and limits

The retirement review checked the public release, tag, product SHA and successful Windows workflow. The release report records 38 automated tests and Windows 11 checks covering restart, drafts, history, pin order, CLI refresh and conflicts. These runtime checks were performed for the release. Final installer verification confirmed a current-user installation, exact installed GUI/CLI SHA-256, Windows startup and local store integrity. A legacy running session without a Copy JSON button was recovered from its existing UI, migrated and checked against the visible source text and pins; older timestamps or earlier confirmed draft variants were not recoverable through that UI. No personal records are included in this repository. Gameplay compatibility was not re-tested.

Windows 10, mixed-DPI monitors, sleep and resume, exclusive fullscreen, raw game input and power loss remain unverified. Listening for a letter combination reserves each letter individually while the panel is hidden. Test the target game before relying on suppression. The [handoff report](docs/STATUS.md) lists the remaining compatibility and scaling work.

## Recovery guide

1. Read [README](README.md) and [data recovery](docs/DATA.md). On an existing installation, run `.\pn.exe backup` from the portable directory and preserve the returned file separately. The default library lives under `%LOCALAPPDATA%\PlayerNotes`. SQLite and JSON backups are plaintext. GitHub contains no personal notes. Export any still-running 0.1 session before closing it.
2. Use the release tag to reproduce the shipped product. Inspect changes on `main` before starting new work. Follow the [development guide](docs/DEVELOPMENT.md) in a separate checkout with Node.js, Rust MSVC, Windows SDK, WebView2 and Python. Recheck toolchain versions and run the locked tests and builds.
3. In a fresh PowerShell window, start both programs from the extracted release directory using an isolated library. These commands create a synthetic player and a backup.

```powershell
$env:PLAYER_NOTES_HOME = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $env:PLAYER_NOTES_HOME "webview"
.\pn.exe players add Mira
.\pn.exe observations add Mira "Called on river"
.\pn.exe doctor
.\pn.exe backup
.\playernotes.exe
```

4. Find Mira, edit a summary, pin the card and restart from the same shell. Verify the history, draft and pin order. Restore the test backup into another empty directory before changing the schema. Recreate planning workspaces only when the new objective requires them.

## Revival history

No feature revival has been recorded. 2026-12-26: final installable packaging and documentation only, preserving the retirement baseline and product commit. Append future revival entries with objective, verified starting commit, checks and scope if development is ever resumed.
