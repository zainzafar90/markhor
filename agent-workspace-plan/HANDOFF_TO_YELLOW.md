# Handoff to Yellow

Yellow, take this repository as the canonical plan for my personal coding workspace. This is a new project; a planning package exists, but no working application or live-provider validation has been established.

Read `AGENTS.md`, `START_HERE.md`, `docs/PRODUCT.md`, `docs/DECISIONS.md`, `docs/ROADMAP.md`, and `state/STATUS.md`. Then read the selected task's contracts and test scenarios. Do not rely on access to my earlier ChatGPT conversation.

Preserve these requirements: T3-like chat UX; Codex-inspired visual polish; native Claude Code, Codex and OpenCode; Pi excluded as a runtime; five-project workflows; very long chats; remote ARM64 execution; mobile access; optional local execution; projectless chats; durable queues; one execution owner; honest recovery. Speed and reliability are foundational, not late optimization tasks.

Before implementation, write a readback identifying the non-negotiables, what is proposed rather than proven, remaining authentication/integration gates, the current repository revision and the next bounded ticket. List any conflicts instead of inventing missing decisions.

Begin with M0-01, then M0-02. Run `python3 tools/check_plan.py`. Pin source revisions and provider versions in the evidence ledger. Verify the permitted authentication and billing route for each native harness. Do not assume a subscription login is licensed for a third-party SDK integration. Use a fake harness for ordinary CI and opt-in live smoke tests for paid services.

Implement in small PR-sized units. Use independent review for concurrency, queues, recovery, persistence and security. Do not put two implementers in the same worktree. Keep current status, debt and lessons in the repository after every task. Never claim tests, provider compatibility or performance results that have not been measured.

You may prepare code and tests within the authorized repository/environment. Public exposure, paid infrastructure, destructive operations, production deployment, credential handling beyond normal supported login, and changes to locked scope require my approval.

The first successful end-to-end demonstration is one native Claude conversation shown on Mac and mobile: both clients observe the same state; simultaneous sends produce one ordered queue; disconnect/reconnect and an API restart do not duplicate execution; a native failure is shown honestly. The long-history performance fixture must already run alongside that work.

Do not build a general workflow designer, a marketplace, another coding harness, a full IDE or a commercial multi-tenant service. Keep the full reference map: T3, Codex, Zeron, Emdash, Orca, DeepSeek and Pi all inform selected parts; none is assumed to be a complete drop-in solution.

If this repository is not available in your coding environment, identify the missing access. Do not pretend the attachment has been committed or that coding tasks have been started. Once access exists, use the versioned plan rather than requesting the original discussion again.
