# Research and evidence ledger

Checked against publicly accessible primary documentation on **23 October 2026**. URLs below are mutable upstream sources, not pinned source commits. M0-01 must record exact release/commit/package versions and licenses before reusing code or shipping adapters.

## Evidence vocabulary

- **User requirement:** grounded in this conversation; not an upstream product claim.
- **Documented:** a source describes the capability; not live-tested here.
- **Proposed:** our design choice or performance target.
- **Verified live:** requires actual commands, versions and results; none exists yet in this pack.
- **Unknown/blocked:** unresolved; must not be silently upgraded to supported.

## Sources

### S01 — OpenAI — Getting started with your dot

Source: https://help.openai.com/en/articles/20001530-getting-started-with-your-dot

Documentation says a dot starts with ChatGPT memory and can create coding tasks in an already-created Codex cloud environment. This does not establish automatic full transfer of this conversation.

### S02 — OpenAI — AGENTS.md instructions

Source: https://learn.chatgpt.com/docs/agent-configuration/agents-md

Repository instruction discovery is documented. Keep the root instruction file small and require task-specific reading; detailed design documents are not assumed to be injected automatically.

### S03 — OpenAI — Codex app-server

Source: https://learn.chatgpt.com/docs/app-server

Documented client protocol includes thread and turn lifecycle, resume/fork, approval events, steer with expected turn identity and cancellation. Exact behavior still needs probes against a pinned binary.

### S04 — Anthropic — Agent SDK overview

Source: https://code.claude.com/docs/en/agent-sdk/overview

Describes embedding the Claude Code loop and warns that third-party products cannot offer claude.ai login/rate limits without prior approval. Treat auth and billing as a gate, not an assumed benefit of the SDK.

### S05 — Anthropic — Work with sessions

Source: https://code.claude.com/docs/en/agent-sdk/sessions

Documents conversation persistence and explicit resume/fork. It distinguishes persisted conversation from filesystem checkpointing; recovery claims must keep those separate.

### S06 — Anthropic — Handle approvals and user input

Source: https://code.claude.com/docs/en/agent-sdk/user-input

Documents permission and user-question handling through the SDK callback. Mobile clients need to control the live request rather than replay a stale stored response.

### S07 — OpenCode — Server

Source: https://opencode.ai/docs/server/

Documents a local headless HTTP service, session endpoints and events. Do not infer missed-event replay guarantees from the existence of SSE.

### S08 — OpenCode — SDK

Source: https://opencode.ai/docs/sdk/

Documents a typed JS/TS client for the server. Direct protocol use remains possible; exact major-version/schema compatibility must be recorded.

### S09 — DeepSeek Harness — Projection cache

Source: https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/session/session-projection-cache/README.md

Describes persisted derived checkpoints with the session log remaining authoritative. Reference for bounded startup/replay, not a benchmark or dependency adoption.

### S10 — DeepSeek — Context caching

Source: https://api-docs.deepseek.com/guides/kv_cache/

Documents provider-side context caching and best-effort behavior. It is different from application transcript caching and is not a controllable shared cache across harnesses.

### S11 — Zeron — Architecture

Source: https://github.com/zeronsh/zeron/blob/main/ARCHITECTURE.md

Describes a Rust headless engine separated from a GPUI viewport. This is a relevant boundary to study, not proof Zeron meets the proposed recovery/performance gates.

### S12 — Emdash — Repository

Source: https://github.com/generalaction/emdash

Workspace/provider implementation reference. No exact provider count, reliability advantage or whole-fork recommendation is locked by this pack.

### S13 — Orca — Repository

Source: https://github.com/stablyai/orca

Remote/mobile architecture reference. No assertion that its current headless lifecycle passes these acceptance scenarios.

### S14 — SQLite — Write-ahead logging

Source: https://www.sqlite.org/wal.html

Documents single-writer WAL behavior, same-host shared-memory constraints and checkpoint interactions. Use short local transactions and test actual concurrency.

### S15 — systemd — Process kill behavior

Source: https://www.freedesktop.org/software/systemd/man/systemd.kill.html

Documents service process-tree termination semantics. Independent units and tested containment are required; a diagram alone does not establish restart survival.

### S16 — Anthropic — Legal and compliance

Source: https://code.claude.com/docs/en/legal-and-compliance

Describes supported integration/auth boundaries. Verify the actual personal integration and any future distribution separately; do not treat this planning pack as authorization or legal advice.

### S17 — T3 Code — Repository

Source: https://github.com/pingdotgg/t3code

UX and orchestration source reference. Earlier chat claims about specific releases/issues are not imported as verified facts without rechecking their exact revisions.

### S18 — Pi — Repository

Source: https://github.com/earendil-works/pi

Session/branching research reference only. The earlier badlogic/pi-mono URL redirected here when checked. Pi remains excluded as a runtime.

### S19 — DeepSeek Harness — Persistence

Source: https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/subsystems/persistence.md

Describes explicit persistence handles and ownership. Study ownership and recovery ideas without assuming a file lease can stop arbitrary external tool side effects.

### S20 — Anthropic — Hosting the Agent SDK

Source: https://code.claude.com/docs/en/agent-sdk/hosting

Describes the native subprocess, local working directory and session storage. The hosting model is not a stateless HTTP wrapper.

## Things this package deliberately does not assert

No standardized speed ranking across these apps. No guaranteed ARM64 compatibility for every project dependency. No guarantee existing subscription tokens may be reused by any SDK wrapper. No exact current VPS price. No unverified T3 issue diagnosis, native artifact publishing parity, complete subagent introspection or exact-once side-effect guarantee. No claim that chat memory carries every detail into Yellow automatically.

## Reuse rules

Before adapting third-party code, record repository, commit, file paths, applicable license/notice obligations, dependencies and boundaries being reused. Preserve required attribution. A permissive top-level license is not proof every bundled asset has the same terms. No third-party implementation code is copied in this planning package.

## Version gate

Record live CLI versions, schemas, auth route, OS/architecture, source commit where available, test results and known gaps. Treat incompatible upgrades as new evidence work, not an automatic update. Do not invent version numbers to make a plan look finished.

## M0-01 execution evidence — 23 October 2026

The original URLs above remain a historical source map. Exact release/source,
schema/package and license pins now live in `evidence/m0-01/`, with dated
documentation fingerprints, actual local commands and explicit auth/host gates.
Read `sources-and-auth.md` there before selecting an integration. The user chose
installed OpenCode 2.0.32 (D23); its v2 schema supersedes legacy route assumptions
from the mutable server/SDK pages. No native capability was live-tested here.


Source inspection coverage is explicit in `evidence/m0-01/source-inspection.md`.
The six reference codebases (T3, Zeron, Emdash, Orca, Pi, DeepSeek Harness) have
metadata/revision/top-level-license pins only in this checkpoint; no implementation
understanding is claimed. Native provider inspection is limited to the listed
schemas, declarations and selected OpenCode files. Trace the relevant pinned
code/tests before borrowing a behavior; see the bounded gaps in that ledger.


A later independent targeted code/test-definition audit is preserved at
`evidence/reference-audit/source-audit.md`, with provenance/hash and limits in its
README. It extends the initial M0-01 metadata-only reference coverage; no upstream
tests, benchmarks, providers or ARM64 operations were executed. Static observations
do not change the architecture or acceptance gates.
