# Player Notes — Release status and next milestone

Verified 2026-12-25. This is a status and acceptance document, not a claim that v0.2.0 exists.

## Current release

| Item | Verified value |
| --- | --- |
| Public release | [v0.1.0-preview.2](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.2) (pre-release) |
| Source | [7d5d146](https://github.com/unraveltao/Player-Notes/commit/7d5d146f7c1e56b9856e0dfb8ece2d43d5df372f), `feat/quick-panel` |
| Embedded app/package version | 0.1.0 |
| Download | [Windows x64 portable ZIP](https://github.com/unraveltao/Player-Notes/releases/download/v0.1.0-preview.2/Player-Notes-v0.1.0-preview.2-windows-x64.zip), 3,920,591 bytes |
| ZIP SHA-256 | `CD03F70340BDDF4AFF4AF60A6F95A040BA65842C10AA82EA16E93381D1DDC291` |
| Build evidence | [Windows CI 51635162211](https://github.com/unraveltao/Player-Notes/actions/runs/51635162211) |
| License | MIT |

**Use the release tag to build the shipped preview.** The default branch currently contains the original spike plus the preview documentation; the Quick Panel release source is tracked separately. An ordinary clone of `main` at the time of this audit is not the release source. No installer or code signature has been produced.

### What the preview does

- Tray-resident native desktop UI; compact 520 × 56 logical-pixel Quick Panel at first launch, configurable global shortcut (default Ctrl+Alt+Shift+P), support for double modifiers.
- Exact/prefix/substring search over this session, keyboard navigation, preview and pin multiple players for comparison.
- Edit player notes, confirm a temporary stash, keep editing without dismissing the panel; Esc hides the panel without clearing the running session.
- Hold the left mouse button for roughly 280 ms to drag the panel; immediate text selection remains separate.

**Important:** Player notes and player lists are **session-only**. Exiting/restarting/reloading clears them. Do not rely on this preview for important notes. The SQLite and MCP components are technical spikes; the Quick Panel is not wired to a persistent production database or approval workflow. No production CLI, AI Game Review, or provider integration is claimed.

## Evidence

| Check | Status / scope |
| --- | --- |
| Windows CI on exact release source | Passed; frontend 11/11, Rust SQLite core 4/4 and MCP 7/7 |
| TypeScript/Vite production build | Passed in release CI |
| MCP STDIO | Actual subprocess initialized, listed tools, responded to health and rejected approval; production read/proposal interfaces not implemented |
| Tauri MSVC build | Native Windows EXE built successfully; no installer |
| Independent local repeat | 11/11 frontend tests, TypeScript `--noEmit` exit 0 on the same clean commit |
| Release ZIP | Packaged and separately downloaded copies both matched the release checksum |
| Windows 11 | Original P0 native health/FK interaction was tested; release CI build is not a fresh end-to-end gameplay run |
| Windows 10, multi-monitor/DPI, borderless/exclusive-fullscreen | Pending actual runtime acceptance |

The [original P0 report](../P0-REPORT.md) preserves the initial spike's historical test state; the observations above supersede it for release status.

## Proposed v0.2.0 — the first durable notes release

Do not advance the version or publish a new artifact merely because a build runs. Keep this scope focused on the actual user need: fast capture during a game, followed by reliable retrieval.

1. Reconcile the reviewed `feat/quick-panel` release code with the maintained branch; preserve the small panel, keyboard/search/compare and brand assets.
2. Implement the shared Rust Core and SQLite file with versioned migration, stable player IDs, same-name identity disambiguation, transactional mutations, foreign keys and recoverable backups. Preserve player profiles separately from match observations.
3. Wire Quick Panel to that Core. Show an explicit proposed change and human confirmation before canonical data is committed. Save and reopen the same notes after a full application restart; rejection does not change stored data.
4. Ensure external CLI/MCP/AI can only read or submit proposals; no callable approval or direct write bypass. Approval/decision is through the trusted human-controlled GUI. Prevent replay, duplicate application and stale reviewed values. Keep audit events.
5. Test backup/export/restore on synthetic data; verify failure and rollback, no silent overwrites. Test the native GUI on Windows 10 and 11, including shortcut conflicts, text selection versus dragging, panel hide/reopen, player identity and restart. Produce signed/unsigned status, exact commit, CI logs, package hash and manual acceptance report.

Only tag v0.2.0 after the durable capture loop and approval/security tests pass, and the intended native runtime is checked. Broader CLI/MCP capabilities and multimodal AI Inbox/Game Review remain later phases, not release-0.2.0 claims.
