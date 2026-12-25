# Player Notes P0 Technical Spike Report

## Historical status at initial handoff: NOT RUN

> Updated 2026-12-25: this section records the original spike's state before execution. Subsequent Windows CI and native checks did run, and the Quick Panel preview was published. See [current verified release status and v0.2.0 roadmap](docs/STATUS.md) for exact release commit, test counts, artifact checksum, limitations and acceptance gate.

No build, runtime, or test command in this deliverable has been executed here. The shared server provides Node 24 and npm 11 but has no Rust, gcc, pkg-config, or GTK. The local Windows 11 machine has Rust and Node, but MSVC availability is not verified. Nothing below claims a passing build or runtime test.

| Check | Actual status | Reason |
| --- | --- | --- |
| Frontend unit tests | NOT RUN | Not executed in this response. |
| TypeScript check and Vite build | NOT RUN | Not executed in this response. |
| spike-core Rust tests | NOT RUN | No Rust/C toolchain on shared server. |
| Tauri native build | NOT RUN | No Rust/GTK on server; Windows MSVC unverified. |
| Native health command runtime | NOT RUN | Requires a built native shell. |
| MCP STDIO tests and smoke | NOT RUN | No Rust/C toolchain on shared server. |
| Windows 11 native build | NOT RUN | MSVC not verified. |
| Windows 10 and 11 runtime acceptance | NOT RUN | Requires actual Windows machines. |

## Scope

P0 reproducible technical spike for the exact display/project name Player Notes. It is a lightweight local-first Windows 10/11 notes and game review tool foundation with no gameplay capture or automation.

Included:

- React and TypeScript frontend built by Vite.
- Tauri 2 Rust shell with a real `native_health` command invoked by a button.
- Explicit browser preview fallback: when Tauri is absent, the button is disabled and no native result is simulated.
- `spike-core` SQLite in-memory spike using bundled rusqlite, with foreign-key and transaction rollback/commit Rust tests.
- Local STDIO MCP-compatible spike supporting `initialize`, `tools/list`, `ping`, and `tools/call` for the harmless read-only `health` tool. No write or approval endpoint exists.
- Frontend unit tests run with Node 24's built-in test runner and TypeScript stripping.

Excluded from P0: packaging, production database access, CLI, MCP write proposals, provider calls, telemetry, gameplay capture, automation, license files, and git remote operations.

## Architecture

- `src/`: Vite + React + TypeScript UI. `src/health.ts` contains runtime and payload guards; `src/health.test.ts` contains frontend unit tests.
- `src-tauri/`: Tauri 2 shell. Identifier is `com.unravel.playernotes`. `native_health` calls `spike_core::health()`.
- `spike-core/src/lib.rs`: SQLite in-memory schema, foreign-key enforcement, transaction smoke, health payload, and Rust tests.
- `spike-core/src/bin/pn-mcp-spike.rs`: newline-delimited JSON-RPC 2.0 STDIO server for MCP-compatible initialize/tools/list and the read-only health tool, plus unit tests. Stdout is protocol-only.
- `bundle.active` is `false`; P0 is not packaged.

## Future security invariant

The following is a P1+ design invariant, not a P0 production feature:

- The GUI uses explicit human confirmation only for every canonical DB mutation.
- CLI, MCP, and AI submit noncanonical proposals and otherwise read only.
- No CLI or MCP approve path and no bypass.
- State, audit, and idempotency are deferred to P1.

P0 has no mutation endpoint at all. MCP exposes only read-only health.

## Prerequisites

Official Tauri prerequisites: https://v2.tauri.app/start/prerequisites/

For native Windows builds prefer the MSVC toolchain:

- Windows 10 or Windows 11.
- Microsoft C++ Build Tools with the MSVC compiler and Windows SDK.
- WebView2 Runtime.
- Rust stable with the `x86_64-pc-windows-msvc` toolchain.
- Node.js and npm.

Verify locally with `rustup show`, `where cl`, and `npm --version`. If the Tauri CLI or Windows toolchain requires icons, Dot can generate a simple icon with the Tauri CLI from a basic PNG, for example `npm run tauri icon path\to\icon.png`; keep generated assets local until Dot handles final license and git checks. No binary assets are included in this manifest.

## Exact commands from repository root

```
npm install
npm run test:frontend
npm run build
cargo test --manifest-path spike-core/Cargo.toml
npm run tauri:dev
npm run tauri:build
```

MCP smoke on POSIX shells:

```
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"health","arguments":{}}}' | cargo run --manifest-path spike-core/Cargo.toml --bin pn-mcp-spike
```

MCP smoke in Windows PowerShell:

```powershell
@(
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"health","arguments":{}}}'
) | cargo run --manifest-path spike-core/Cargo.toml --bin pn-mcp-spike
```

## Windows validation order

1. Run the native Windows 11 MSVC build first, using the commands above.
2. Run frontend, spike-core, and MCP tests on Windows.
3. Launch the native shell and verify the button returns the genuine Rust health payload.
4. Actual Windows 10 and Windows 11 runtime tests are required before any later production claim. Neither has been performed for this P0 deliverable.

License release approval is tracked separately; Dot handles license and git operations after independent checks. No license or remote operation is inserted in this code.

## Independent P0 verification (server)

- 2026-12-24: actual server `npm install --ignore-scripts --no-audit --no-fund` succeeded, package-lock generated; `npm run test:frontend` 4/4 passed; `npm run build` TypeScript/Vite successful (3 output files). No native runtime or persistent player database exercised.
- Dot added explicit restrictive production CSP following the Tauri security docs, actual subprocess MCP smoke, a minimal neutral P0 placeholder icon only (not the final application brand), and Windows CI. The selected black/gold card UI and distinct square application icon will be addressed in P2. Windows native build and actual launch/health interaction require evidence before P0 acceptance.
