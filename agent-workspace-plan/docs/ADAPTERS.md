# Native harness adapter plan

## Contract and scope

A native adapter controls a provider's documented session interface. It must not reconstruct the model prompt itself, replace the agent loop, scrape a terminal as its authoritative state source or impersonate a first-party client.

Minimum operations: start conversation binding; submit turn; stream structured output; identify a terminal turn; cancel; surface/resolve permissions and questions; record native session identity; query/reconcile where supported; resume or explicitly reject resume; expose capabilities and diagnostics.

Every operation has `documented`, `tested`, `unsupported` or `unknown` capability evidence. A documented API is not a passed integration test. `spec/adapter-matrix.json` intentionally starts with live testing unset.

## Claude Code

The official Agent SDK exposes the Claude Code agent loop through a library and documented sessions and approval interfaces [S04–S06]. The proposed integration is a narrowly scoped TypeScript bridge when full SDK control is required. A documented CLI streaming route may be used only if the M0 probes establish all required semantics and permitted authentication.

Gate: verify current official auth rules for this personal integration, distinguish CLI usage from embedding/redistribution, and record whether usage is billed through API or an existing supported account route. Anthropic's documentation restricts offering claude.ai login/rate limits in third-party products without approval [S04, S16]. Do not assume that because a token works technically it is an authorized integration. Do not extract or repackage OAuth credentials. A commercial/multi-user extension needs a separate review.

Test explicit native session IDs rather than “continue the latest.” Verify cwd/config loading, permissions, skills/hooks/MCP behavior, streaming partials, questions, cancellation, native transcript persistence, subprocess descendants and interrupted-turn behavior. SDK defaults may differ from the user's normal CLI configuration; configure and test rather than asserting parity.

If the approved route changes cost, make it visible before implementation. Authentication is a blocking product assumption, not a cleanup ticket.

## Codex

Use the official app-server interface for threads, turns, structured events, approvals and cancellation. It documents thread resume/fork and a separate steer operation with expected turn identity [S03]. Pin the binary version and generate/validate protocol types from that version where supported.

Test startup handshake, login route on a headless host, thread and turn IDs, request/notification distinction, concurrent requests, approval responses, stop/terminal ordering, native history query, resume after process death and review targets. Account entitlements/model availability are discovered, not hard-coded. “Sol” is a model selection used by the user, not another execution runtime.

Start with a small failure-isolated app-server process scope. Multiplexing many app conversations into one provider process requires explicit ownership/isolation tests; it is an optimization, not the initial assumption.

## OpenCode

Use the documented local headless HTTP server and structured session/event API [S07–S08]. Bind internally and authenticate it; the app gateway is the external boundary. DeepSeek remains configured through the user's supported OpenCode provider route.

Verify the exact installed OpenCode major version, endpoints/schema, event behavior, permission APIs, session resume and model identifiers. Do not assume an SSE reconnect includes events missed during a disconnect. Reconcile through native message/session queries where supported. Test provider authentication failure and model config changes without losing queue identity.

Scope one server instance per explicitly owned environment/workspace as supported by the current API. If instances multiplex sessions, map every event to a native session and contain the failure domain. Never let two wrappers independently attach as controlling owners to the same session.

## Capabilities that must not be invented

Steer, child-agent trees, exact token-cache metrics, subagent cancellation, model switching, conversation forking, filesystem rewind, replayable native events and mid-tool recovery differ by provider/version. Expose only proven capabilities. The UI can show a clear unsupported action rather than faking equivalence.

## Cache boundaries

Provider inference caching remains provider-owned. Reuse genuine native sessions and stable supported settings, but do not rewrite hidden prompts or claim cross-provider cache sharing. DeepSeek's API cache is best-effort and prefix-oriented; no savings percentage is promised [S10].

Application caches are ours: transcript pages, projected sidebar/activity, FTS results, parsed display blocks and immutable artifact thumbnails. Build caches are a third category with independent invalidation/security/retention rules. Cache metrics unavailable from a native harness are shown as unavailable, not guessed.

## M0 probe output per adapter

Record host OS/architecture; provider version; documented auth method and billing type; tested capabilities; redacted raw events; native identifiers; disconnect and crash observations; exact test commands; known gaps; source URLs and source revision/check date. Include unsuccessful probes. A minimal successful text reply is not enough to declare an adapter production-ready.

## M0-01 checkpoint — 23 October 2026

See `evidence/m0-01/README.md` and `spec/adapter-matrix.json` for local versions,
immutable source/schema/license pins, route-specific capabilities and blockers.
Local Mac inventory is not Linux ARM64 verification; no live probes ran.

D23 selects installed **OpenCode 2.0.32**. Its v2 `/api/...` schema is pinned at
`843a6c514e606b436a7fe713422ace0a93ad3d61`; the older server/SDK links above are
historical references, not that binary's contract. Generic v2 events are volatile;
a separate experimental session log documents replay. Steer lacks an expected
active-turn ID. Do not downgrade or assert compatibility from old docs.

Claude unmodified CLI subscription login is a documented candidate distinct from
SDK embedding restrictions. Codex legacy app-server hosted auth and the documented
SIWC VM/native route require applicability review. Auth, billing, lifecycle and
target-host gates remain open; no provider or architecture switch is authorized.
