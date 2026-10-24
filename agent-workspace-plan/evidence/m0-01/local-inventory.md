# Local tool inventory

Observed 2026-10-23T14:16:47Z on this Mac. No login/status command, token/config
store, keychain or credential environment value was inspected or copied.
Version/help commands are metadata evidence, not inference or lifecycle probes.

| Command (cwd `/tmp`) | Actual result | Exit |
|---|---|---:|
| `uname -srm` | `Darwin 25.5.0 arm64` | 0 |
| `sw_vers` | macOS `26.5.1`, build `25F80` | 0 |
| `git --version` | `2.50.1 (Apple Git-155)` | 0 |
| `python3 --version` | `3.14.7` | 0 |
| `node --version` | `v22.23.1` | 0 |
| `pnpm --version` | `10.27.0` | 0 |
| `rustc --version` | `1.99.0 (b940084d7 2026-09-28)` | 0 |
| `cargo --version` | `1.99.0 (5f94df478 2026-08-27)` | 0 |
| `claude --version` | `2.1.309 (Claude Code)` | 0 |
| `codex --version` | `codex-cli 0.164.0`; incidental PATH alias write warning | 0 |
| `opencode --version` | EPERM opening its normal log outside writable roots | 1 |
| `opencode --version` with four XDG dirs in a fresh temp directory | `opencode v2.0.32` | 0 |

The first OpenCode invocation failed before version output. The retry changed
only child-process XDG paths to disposable directories. It did not change saved
configuration, auth or security settings. The temporary directories were removed
by `TemporaryDirectory`; no native server or pairing flow was started.
Codex reported `Operation not permitted (os error 1)` for optional PATH aliases;
the requested metadata/schema commands succeeded. No alias permission was added.

## Resolved executable identity

`shutil.which`, `ls -l` and `Path.resolve()` established:

| Tool | Resolved target | SHA-256 measured from that file |
|---|---|---|
| Claude | `/Users/zainzafar/.local/share/claude/versions/2.1.309` | `5eadc0009cdcdbc0d06e58110d7b2baf88ced6088b1c33a60a21217fe410619c` |
| Codex entry JS | `/Users/zainzafar/.local/lib/node_modules/@openai/codex/bin/codex.js` | `61b0194f3bb6534439c8d26a3ed57d0805f84b884588b761795323eeb92fcf70` |
| OpenCode | `/opt/homebrew/Cellar/opencode-v2/2.0.32/bin/opencode` | `e43ec2df6f36842fd17d1a71a866acb9a84884b489988376c19bf9a7250dabbf` |

File sizes respectively: 275923296, 8790 and 186957968 bytes. Codex's digest
identifies its JS entry point, not the platform-native executable or entire
installation. Installed `@openai/codex/package.json` reports `0.164.0`,
`Apache-2.0`, and optional `@openai/codex-linux-arm64` at the matching version.
Package availability is not Linux execution evidence.

## Scope of conclusions

All versions above are **local macOS ARM64 inventory**. `os_arch_verified` stays
false in the adapter matrix because its target is Linux ARM64. No Linux host,
project dependency build, Docker/browser automation compatibility, authentication
success, billing/entitlement check, session behavior or runtime benchmark was
established. Node/Rust versions are observations, not selected application pins.
The SDK `0.3.309` was downloaded for metadata/types only; it was not installed.
