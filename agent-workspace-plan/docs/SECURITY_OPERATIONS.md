# Security, operations and cost boundaries

## 1. Deployment envelope

One personal Linux ARM64 host is the initial remote authority. Client UI assets, API, supervisor, SQLite and agents live there. No managed database, Redis cluster, Kubernetes, mandatory relay subscription or separate web-hosting bill is required by this design. Native model/subscription/API costs remain separate and must be verified for the chosen integrations.

The exact VPS price, stock, tax, IP and backup charges are not established by this plan. Earlier conversation quotes are not purchasing evidence. Choose the host from actual measured resource needs and live checkout. Approximately 256 GB or more of workspace storage is a user constraint, not a recommendation to add a terabyte by default.

## 2. Access boundary

Use private network access such as the user's Tailscale setup where appropriate, with authenticated HTTPS at the application boundary. Verify the network service's current entitlement rather than assuming an indefinite free plan. Bind native provider services and internal IPC locally. Never expose raw Codex/Claude/OpenCode control ports on the public internet.

A non-root development account owns workspace files. Application credentials are separate from provider credentials. Use revocable device access, short-lived sessions where appropriate, secure/HTTP-only cookies for browser auth, CSRF/origin checks and strict CORS. Private networking is not a substitute for application authorization.

Initial pairing uses a one-time short-lived code/token through an authenticated administrative path. Do not put durable secrets in URLs, shell history, Git or screenshots. Revoke a device server-side; clear cached private data on logout as far as browser storage control allows.

## 3. Provider credentials

Use documented login/auth flows. Credentials remain on the execution host or approved OS secret store, not synchronized to every viewing device. Redact auth headers, secrets and relevant environment values from logs. A support bundle excludes secrets and private code by default.

Do not manufacture third-party subscription login support. M0 records authentication and billing evidence. An API-only path must be disclosed before paid execution. A future public product requires a separate auth/licensing/security review.

## 4. Agent and repository risk

Git worktrees isolate changes, not trust. Preserve native approval/sandbox policies. Arbitrary repository scripts and agent tool commands can execute code. Use stronger container/OS isolation for untrusted work, limit network/mount privileges where practical and never equate a projectless scratch directory with a secure sandbox.

Keep the control plane's own config and signing/auth secrets inaccessible to project tools where possible. Do not give every agent privileged access to the supervisor API. Any future agent-to-agent delegation tool gets narrow conversation/workflow-scoped authority, not arbitrary host administration.

## 5. Process containment

Independently supervised workers must have their own process-tree containment and resource ceilings. A worker failure should not leave invisible descendant shells executing while a replacement starts. Validate Linux service/cgroup behavior [S15]; do not use permissive process-kill settings as a shortcut to persistence.

Reserve RAM/CPU for gateway, storage and the OS. Track per-runner and descendant usage. Native subagents may not all be visible through APIs, but contained process resource usage can still be measured. Kernel limits can constrain usage; they cannot guarantee a specific build concurrency pattern without launch interception.

## 6. Disk management

Expose category sizes: repositories/worktrees, package cache, build outputs, Docker, native sessions, application journal, blobs, backups. Set warnings and a reserve floor based on the host. Reject new high-volume work before disk exhaustion; never delete current work automatically to make a dashboard green.

Cleanup is explicit or limited to documented safe cache policies. Do not remove a dirty worktree, untracked files, native transcript, approved artifact or active process directory without confirmation. Use shared package download caches where supported; do not share mutable `node_modules` across incompatible worktrees blindly.

Journal retention and blob garbage collection are separate from logical chat archiving. A long chat is not disposable because it is old.

## 7. Backup and restore

Back up application SQLite through a consistent backup mechanism, blobs with a verified manifest, native session files through a compatible method, and workspace changes not captured by a remote Git repository. Git push alone does not preserve untracked/ignored work, queues or conversations.

Use an encrypted off-host backup target chosen by the user. Provider secrets require a deliberate separate encrypted backup policy or re-authentication plan. Quiesce writers when required to obtain a coherent native snapshot; do not claim a live copy of an undocumented provider store is guaranteed consistent.

Record what a backup covers and its timestamp/watermark. Restore into an isolated environment with execution disabled. Verify files and journal, change journal generation, inspect interrupted runs and re-authenticate safely. Only then enable commands. Measure achieved recovery point/time instead of promising a zero-loss restore.

## 8. Upgrade and rollback

Pin tested provider and app versions. Before upgrade: snapshot supported stores, record versions, stop admitting new work and drain/pause according to policy. Migrate application schema transactionally where possible. Test upgrade from the preceding version and restore-based rollback when migrations are not reversible.

An older binary must refuse an unsupported newer schema rather than corrupt it. Client/server protocol mismatch should be explicit and allow safe read-only diagnostics. Never upgrade providers in the middle of an active turn automatically.

## 9. Minimal observability

Structured logs include environment, command, conversation, run, binding and owner IDs; state transitions; queue latency; dispatch uncertainty; DB busy/WAL statistics; stream lag; process liveness; memory; disk and restart reasons. Do not log complete private prompts by default just to debug counters.

Provide a diagnostics view and exportable redacted bundle. Heartbeats distinguish control-plane reachability from native progress. Rate limits and provider auth failures have separate categories from network disconnects and tool failures.

## 10. Security release gate

Test rejected unauthenticated mutations, revoked devices, stale approvals, command replay with altered payload, path traversal, generated HTML attempting to call control APIs, artifact cross-origin isolation, malicious oversized outputs and accidental secret inclusion in logs/backups. A polished UI does not waive these tests.
