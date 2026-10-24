# Start here — the project in one page

## The goal

Build Zain a personal, lean, remote-first coding workspace that feels as good to use as T3 Code, aims for the visual polish he likes in Codex, and treats long-chat speed, queues, multi-device consistency and recovery as first-class requirements.

Keep native Claude Code, Codex and OpenCode. Do not build another model/tool loop. Pi is a research reference only, explicitly **not** a runtime dependency.

## Workload and pain

Zain normally runs around five implementation sessions across different projects, with Claude doing implementation, Codex/Sol reviews and OpenCode/DeepSeek work, sometimes with subagents. His Mac has 24 GB RAM and a 512 GB SSD, sometimes only about 50 GB free. The remote workspace should have roughly 256 GB or more of usable development storage; the exact VPS has not been established as purchased.

Pain points: stale native sessions, visible history without recoverable provider context, stuck Working states, confusing settle/unsettle behavior, unreliable queues, duplicate execution after reconnect, desktop/mobile state disagreement, very long conversations, and losing access when the Mac sleeps or SSH breaks.

## Product boundaries

- One owner; initially one always-on Hetzner/Linux ARM64 environment.
- Mac browser/PWA and iPhone access to the same remote conversations.
- Optional local Mac environment through the same protocol; a conversation has one execution home at a time.
- Projectless chats with a real, isolated scratch directory; projects/worktrees are optional associations.
- One active execution owner per native session; explicit queue, steer and interrupt semantics.
- UI history is durable; provider context is native-harness-owned. Never pretend a transcript restores missing model context.
- No invisible automatic execution migration, model changes, queue drain, archive action or retry of uncertain side effects.

## Proposed technical direction

Small independent application, not a whole-product fork. Rust/Tokio runtime; React/TypeScript/Vite client; SQLite WAL on local disk; HTTP commands and replayable SSE; narrowly scoped native adapter bridges. A Tauri wrapper is later packaging, not a prerequisite. Linux service management keeps API, supervisor and session runners in separate lifetimes.

These are **proposed engineering choices**, not user-approved proof of superiority. Change only through an ADR with evidence, not an agent's preference for a new framework. Zeron remains the strongest engine/performance reference; Emdash, Orca, T3, Pi and DeepSeek remain targeted references.

## What must happen first

1. Read this pack and record a readback in `state/STATUS.md` identifying constraints, exclusions, unresolved gates and the first task.
2. Validate the package using `python3 tools/check_plan.py`.
3. Execute M0-01 and M0-02: pin versions/sources and test native authentication, streaming, approvals, cancellation and explicit session resume.
4. Build the fake-harness failure fixture and long-history fixture before expanding product features.
5. Deliver one real Claude session to two clients with durable events and correct reconnect. If the Claude integration/auth path is blocked, report it and continue only with fake-harness/UI work; do not silently switch provider or billing.

## Non-negotiable truthfulness

“No double accepted commands” is not “exactly-once external effects.” A machine reboot kills processes. A stale heartbeat alone is not proof an agent died. A parent agent's completion does not prove every detached subprocess is finished. A passing mock test is not a live-provider test. A cached transcript is not native model context.

## Status at handoff

Plan prepared. Application code: none. Native compatibility tests: not run. Performance measurements: not run. Deployment: not performed. First executable task: M0-01. See `state/STATUS.md`.
