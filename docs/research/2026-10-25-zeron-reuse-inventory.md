# Zeron (deesign) reuse inventory

2026-10-25, read-only inventory of `~/explore/deesign` (MIT, Copyright (c) 2026 Wing; keep notices per ported area;
Claude model catalog there mirrors t3code, see its THIRD_PARTY_NOTICES.md).

## Verdict

Take little of the UI: its look is the opposite of Markhor's direction (12 px radii, blue accent, 12 px type) and its
code breaks ENGINEERING.md (PascalCase files, brace-less ifs, long lines), so every port is a rewrite. Its "sandbox"
is an allowlist for design runs that turns off the user's own tools, the opposite of Markhor's native rule; only its
OpenCode server runs under an OS sandbox, with a key relay that would need credential reads.

## Worth taking, in order

| # | Piece | Source | Effort |
|---|---|---|---|
| 1 | Error-text secret masking (`withoutSecrets`) | `apps/studio-web/src/engine/error-mask*.ts`, `error-scrub.ts`, `error-decode.ts` | S |
| 2 | Agent sandbox health check (userns / bwrap probe) | `crates/harness/src/opencode/server_sandbox.rs::works()` | S |
| 3 | Theme palettes → CSS variables for code colours | `crates/theme` | S |
| 4 | `placement`, Segmented, Tooltip (restyled sharp) | `apps/studio-web/src/ui/` | S |
| 5 | Streaming Markdown "mend" (close half-written `**`, `` ` ``, links) in the worker | `crates/markdown/src/mend.rs` (413) | M |
| 6 | Model and effort picker UI (needs server catalogs + contract) | `apps/studio-web/src/agent-picker/` (848) | M–L |
| 7 | Native pi adapter (JSONL RPC, Pi ≥ 0.85.1) | `crates/harness/src/pi/` + `PROTOCOL.md` | M–L |
| 8 | ACP adapter (Grok, Devin, Hermes, Antigravity) | `crates/harness/src/acp/` (6k-line file) | L |
| 9 | Cursor (pinned beta SDK, separate API key) | `crates/harness/src/cursor/` | L, optional |
| 10 | OpenCode OS sandbox + key relay | `isolation*.rs`, `fence_relay*.rs` | L, security sign-off |

## Don't take

Design-tool UI (`project/`, `style-picker/`, attachments, fixtures), the engine RPC and Tauri shell, deesign's own
Claude/Codex/OpenCode drivers (Markhor's are live-tested), the design allowlists, the token palette, new icon/avatar
dependencies, auto-downloading installers, voice crates, `acp/mod.rs` as is.

Bench hooks any UI change must keep: `.transcript[data-phase][data-conversation-id]`, `.transcript-row`,
`.conversation-row[data-conversation-id]`, `[data-connection]`, `.assistant-text`.
