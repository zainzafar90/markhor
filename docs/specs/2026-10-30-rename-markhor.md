# Rename: Zenro becomes Markhor

2026-10-30. Plan, not started. Runs last, after the open mobile phase 3 lanes merge, as one lane with nothing else in flight (it touches about 3,155 files).

## Size

About 12,100 case-insensitive occurrences of `zenro` in 3,155 tracked files; 392 tracked paths contain it (mostly `apps/ios/Zenro/` and `apps/android/.../local/zenro/mobile/`); 39 `ZENRO_*` environment variables; about 30 web storage keys; three deep-link hosts (`zenro://chat`, `zenro://pair`, `zenro://settings`). Estimate: one builder, about a day, mostly running the gates.

## Principle

Rename every name a person reads or a developer types. Keep every string already stored or exchanged working: user data, installed services, paired phones, and messages between a renamed build and an old one. The live install on the Mac (`~/.zenro`, `~/.local/bin/zenro`, launchd `local.zenro`) and the VPS are not touched by the lane; Zain switches them with the checklist at the end.

## 1. Rename (mechanical, one commit)

| Area | From | To |
|---|---|---|
| Product text, docs, README, AGENTS.md | Zenro / zenro / ZENRO | Markhor / markhor / MARKHOR |
| Cargo packages and libs | `zenro-*`, `zenro_*` | `markhor-*`, `markhor_*` (directories with neutral names stay) |
| CLI binary | `zenro` | `markhor` |
| Web files and symbols | `zenro-api.ts`, `ZenroServer`, `ZenroEvent`, `zenro-ui-*` classes and CSS variables | `markhor-*` equivalents, every import updated |
| iOS | `apps/ios/Zenro`, `Zenro.xcodeproj`, target and scheme `Zenro`, UniFFI namespace `zenro_core` | `apps/ios/Markhor`, `Markhor.xcodeproj`, `Markhor`, `markhor_core` |
| Android | Kotlin packages `local.zenro.mobile.*`, Gradle `namespace` | `local.markhor.mobile.*` (directories moved) |
| Desktop | product name, window title, menus | Markhor |
| Scripts, CI, launch configs | `zenro` | `markhor` |

Paths move with `git mv`; contents change with a case-preserving replace that skips the frozen list below.

## 2. Frozen (never renamed)

- **Hash and id domains**: `zenro-send-again`, `zenro-retry-failed`, `zenro.cmd.v1`, `zenro.submit.v1`, `zenro.steer.v1`, `zenro.send.v1`, `zenro.transfer.v1` and any other string fed to a hash or used to derive an id. Renaming them changes ids, so the same message would get a new id and the run-once guarantee between an old and a new client would break.
- **Platform identifiers**: the Claude MCP server name `zenro` (saved permission rules match `mcp__zenro__*`); iOS bundle id and Android `applicationId` `local.zenro.mobile`; Keychain service `local.zenro.mobile` / `pairing-v2`; Android vault prefs and key alias; Tauri `identifier` `local.zenro.desktop`. Changing them makes a new app that loses its pairing and stored data. Revisit only with a planned re-pair.
- **Stored schema tags** read back from disk or the database (`zenro.intake.v1`, `zenro.environments.v1/v2` and the like): readers accept the old spelling forever; writers may switch to the new one only if every reader accepts both.
- **The data folder `~/.zenro`** on existing installs, and the file names inside it: the database stores absolute paths under it (scratch chats, managed accounts), so it never moves.
- **Names no one reads** (never shown to anyone; renaming only risks data): every `localStorage`, `sessionStorage` and IndexedDB key (`zenro.*`, `zenro-*`, `<origin>|zenro.*`), the desktop page bridge `zenro.token` key, iOS `UserDefaults` keys (`zenro.theme`, `zenro.roundness`, `zenro.haptics`), the `__zenro` preview cookie names (both prefixes are still stripped and reserved) and the `zenro.open-chat` push message (pages also accept `markhor.open-chat`).

## 3. Compatibility (each with a test)

1. **Data directory**: default `~/.zenro` if it exists, else `~/.markhor` (logged once when old). `--data-dir` wins; `MARKHOR_DATA_DIR` is an explicit override in the installers.
2. **Environment variables**: one helper reads `MARKHOR_X`, then `ZENRO_X`. Scripts set the new names.
3. **Wire**: media parameters (`zenro-worktrees=1`, `zenro-summary=1`) and any header or tag exchanged between server and client: send the new spelling, accept both, so a renamed client works with an old server and the reverse. Contract fields keep serde aliases for the old spelling.
4. **Browser storage**: keys are frozen (section 2); no migration or repair (no browser outside tests ever ran a renamed build).
5. **Deep links**: register `markhor://` and keep accepting `zenro://` in iOS, Android, desktop and the core's link parser.
6. **launchd and install scripts**: new installs use label `local.markhor` and binary `markhor`; scripts never stop, unload or overwrite an existing `local.zenro` job.

## 4. Gates

`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; server tests in batches small enough for the disk (the full suite needs over 30 GB of build output on this Mac: run the lib tests plus each integration test in groups, deleting test binaries between groups, or run the full suite on CI); `cargo test -p markhor-contract -p markhor-mobile`; `apps/web`: `pnpm typecheck`, `pnpm tokens:check`, `pnpm test`; desktop `cargo check` on its crate; iOS simulator build of `Markhor.xcodeproj`; Android `assembleDebug testDebugUnitTest`. A final `git grep -i zenro` lists only the frozen strings, the compat readers, this document and history references, each group named in the lane's report.

## 5. Switch-over checklist (for Zain, after the merge)

1. Stop the Mac server: `launchctl bootout gui/$(id -u)/local.zenro`.
2. Build and install `markhor` to `~/.local/bin/markhor`.
3. Keep `~/.zenro` (the new server reads it in place); never move it.
4. Write `~/Library/LaunchAgents/local.markhor.plist` with the same arguments as `local.zenro.plist` (binary path changed), load it, then remove the old plist.
5. VPS: stop the service, install the new binary under the new name, update the service unit, keep the data directory, start it.
6. Phones and desktop keep their pairing (ids unchanged). Reinstall them from the renamed projects when convenient.
7. Optional: rename the GitHub repository; GitHub redirects the old URL.
