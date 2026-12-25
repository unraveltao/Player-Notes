# Final Windows installer

## Scope

The release remains [v0.2.0-preview.1](https://github.com/unraveltao/Player-Notes/releases/tag/v0.2.0-preview.1), an unsigned Windows x64 preview, not a stable release. The product commit is `1d7738afdb4a19f8a62da3aa8b78792b51d240e7`. No application code, schema, portable ZIP, tags, or license changed in the final packaging pass.

- [Installer](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/Player-Notes-v0.2.0-preview.1-windows-x64-setup.exe) — 3,131,467 bytes; SHA-256 `ca5c47e1f7b27c78b10303ba412ba6421fa4e760ab9426fc5a561fd719817e2e`.
- [Installer checksum](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/INSTALLER-SHA256SUMS.txt) and [packaging report](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/INSTALLER-REPORT.md).
- The original [portable ZIP](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/Player-Notes-v0.2.0-preview.1-windows-x64.zip) is retained; its SHA-256 is `67d2e6c252787766275e63a751ccf0f74a2cd814a82ec9f20d084557c8fda8f1`.

## Verification

Tauri CLI 2.13.1 and NSIS 3.13 bundled the exact released binaries (no binary patching). Seven fresh isolated CLI checks passed, including Unicode edits, backup and restore. On a second Windows 11 computer the current-user installer exited 0 and registered uninstall information; the installed GUI and CLI matched the exact published binary hashes, the GUI started, and CLI integrity checks passed. Legacy UI recovery was necessary because preview.1 did not have Copy JSON; recovered visible text and pin membership were checked against the migrated SQLite store before old application exit. Exact historical timestamps and prior confirmed draft variants not exposed by the legacy UI cannot be guaranteed. The database, JSON and backups stayed local; no personal data was published.

- GUI SHA-256 `f5f2e5e9e117870b7017d652e55d3c30adda49f0d06ad15705f48496c55b1ea1`
- CLI SHA-256 `f006e14c877aa93df1afe83151a066be661b962002ac8c521d82058aef0b2256`

The original 38 automated tests are documented in [STATUS.md](STATUS.md); they were not falsely rerun for this binary-only packaging. Windows 10, exclusive fullscreen, mixed DPI and other prior limits remain unverified.

## Reproduce the packaging

Start with an isolated checkout of the exact product tag and the verified portable ZIP. With Tauri CLI 2.13.1 installed from the checked-out lockfile and the Windows MSVC Rust toolchain available:

1. Extract the ZIP, verify its SHA-256 and both executable hashes above.
2. Copy `playernotes.exe` to the isolated Cargo target's `release/` directory. Copy `pn.exe` to `src-tauri/binaries/pn-x86_64-pc-windows-msvc.exe`. Do not modify either executable.
3. Set the isolated `CARGO_TARGET_DIR` and `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc`. Create this local configuration override (do not change the archived source configuration):

```json
{"bundle":{"active":true,"targets":["nsis"],"externalBin":["binaries/pn"],"windows":{"nsis":{"installMode":"currentUser"}}}}
```

4. Run `npm run tauri -- bundle --bundles nsis --config installer-config.json --ci --no-sign --no-binary-patching`. Inspect the generated NSIS script and confirm both executable hashes are preserved. Verify the output, install into an authorized environment and test the installed CLI against a synthetic or backed-up library. An unsigned NSIS rebuild may produce different installer bytes; the published checksum verifies the distributed artifact.

Use the [data migration guide](DATA.md) to preserve older records. The project remains retired; this is a packaging and recovery record, not a restart of development.
