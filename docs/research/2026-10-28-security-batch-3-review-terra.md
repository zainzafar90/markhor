NEEDS FIX

Reviewed `aef3d6bc` against `2fb280b0`; these are source-level dispositions.

1. **CLOSED** — [spawn-extras.rs:25](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/adapter-codex/src/spawn-extras.rs:25): the Codex 0.146 token-snapshot scenario now disables shell snapshots.
2. **STILL OPEN** — [dispatch-run.rs:74](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/dispatch/dispatch-run.rs:74): lowering the parent *after* the ceiling check but before launch still allows the claimed FullAccess controls to run.
3. **STILL OPEN** — [preview-scan.rs:155](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/preview/preview-scan.rs:155): with IPv6-only wildcard A and mapped-IPv4 B, discovery can attribute B to A. The gateway can forward to B before the first sweep.
4. **STILL OPEN** — [mcp-project-setting.rs:41](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/mcp/mcp-project-setting.rs:41): a concurrent on can commit after off’s database commit but before its generation revocation; an old create can then commit.
5. **STILL OPEN** — [mcp-tool-create.rs:139](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/mcp/mcp-tool-create.rs:139): if a post-checkout hook fails after creating the worktree, preparation returns before cleanup. [Git retains that worktree on hook failure](https://github.com/git/git/blob/master/builtin/worktree.c#L565-L579).
6. **STILL OPEN** — [preview-permissions-policy.rs:33](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/preview/preview-permissions-policy.rs:33): `geolocation=("a\q")` passes this validator but is invalid under [structured-field rules](https://www.rfc-editor.org/rfc/rfc8941.html#section-3.3.3), so [Chromium rejects the combined policy](https://chromium.googlesource.com/chromium/src/third_party/%2B/3b923b26fd689940fd996ea4c7e415c38708b7c0/blink/renderer/core/permissions_policy/permissions_policy_parser.cc).
7. **STILL OPEN** — [preview-scan-parse.rs:49](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/preview/preview-scan-parse.rs:49): permission-denied reads now fail closed, but a missing `/proc/net/tcp` is still skipped when `tcp6` is readable.

**New P1 — data loss:** [mcp-tool-create.rs:177](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/mcp/mcp-tool-create.rs:177) treats an adopted worktree as newly created. Retry after a crash, modify that worktree, then revoke the create: [cleanup](/Users/zainzafar/projects/fun/zenro/.claude/worktrees/agent-a418bf10bb9e529f7/crates/server/src/worktree/worktree-discard.rs:9) force-deletes its edits and branch. Track whether the call created it and preserve existing or modified work.

The reverted interfaces have no remaining source references; integration with PR #41 remains untested. Full `git diff --check` reports a blank line at EOF in the review document.

🟡 Fixes pending; confidence 90% from source traces. No builds or runtime checks.

