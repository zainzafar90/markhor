# Product specification

## 1. Problem and success

Zain wants a personal coding workspace for approximately five parallel implementation conversations across different repositories, with Codex reviews and OpenCode/DeepSeek assistance. The Mac should primarily be the interface; repositories, dependencies, builds, tests and agent processes should normally reside on a persistent remote development machine.

The product succeeds when the same conversations are usable from Mac and phone, long histories remain responsive, accepted prompts have unambiguous queue state, and crashes never masquerade as completed or still-running work. It need not guarantee that every provider turn can resume automatically.

This is a **control plane and interface around existing harnesses**. It does not replace their reasoning loops, tools, compaction or authentication models.

## 2. User evidence preserved

The user likes T3's conversation-oriented UX, cross-agent possibilities and projectless chats. He values Codex's visual polish and his experience of Claude Code's reliability. He reports stale T3 sessions, lost context despite visible chat history, stuck Working states, failed resumption, queue bugs and multi-device inconsistencies that can lead to two executions of the same conversation. These are user-reported symptoms, not a diagnosis of a particular upstream version.

The Mac has 24 GB RAM and a 512 GB SSD, with free space sometimes around 50 GB. Linux ARM64 on Hetzner is the planned execution environment; roughly 256 GB or more of development storage is acceptable. Native Mac/iOS-specific workloads must still have a local execution route.

## 3. Core user journeys

### A. Normal remote work

Choose an environment, optionally choose a project/worktree, choose Claude/Codex/OpenCode and a supported model, then send a prompt. See a committed message, active run, tool activity, approvals and output. Closing the UI does not stop the run.

### B. Two devices at once

Mac and phone open one conversation. Each can send a different message. The server assigns queue order. Repeated transport retries do not create new commands. A pending approval answered on the Mac becomes resolved on the phone. Device-local scroll and drafts do not fight each other.

### C. Recovery

The UI distinguishes connection loss from execution failure. Reconnect retrieves a consistent snapshot and missing committed events. Provider crash recovery explains whether native resumption is possible, whether an operation's outcome is unknown, or whether a new handoff session is required. No silent duplicate execution.

### D. Very long conversations

Open recent content immediately, search historical text on the server, jump to a result, and fetch older blocks on demand. Large logs, diffs and attachments are separate payloads. A live response does not cause old messages to reparse.

### E. Projectless chat

Start a conversation without selecting a repository. Its scratch working directory is explicit. Tools cannot accidentally inherit another project's current directory or credentials. Later linking or forking into a project is an explicit operation, not a silent working-directory change.

### F. Implementation and review

Claude implements in a worktree. The user invokes a bounded Codex review of an explicit immutable commit or diff snapshot. Findings return as a linked review artifact. Applying findings is a separate authorized action. A later opt-in workflow can coordinate implement → review → fix → verify.

### G. Local exception

Choose the local Mac environment for Xcode/native work. The session remains hosted there; the system does not pretend that local and remote files are synchronized. When the Mac sleeps, that local environment is unavailable. Remote work continues independently.

## 4. V1 scope

Three native harness integrations; authenticated private access; standalone and project chats; durable transcripts and queues; explicit approvals/cancellation; native-session mapping; diagnostics/recovery; long-history search and virtualization; optional Git worktrees; useful diffs; lightweight artifact/file views; mobile chat/approval/review parity; one bounded cross-provider review workflow; basic backup/restore and safe upgrades.

Mobile must be useful early, not deferred until all desktop features ship. Performance fixtures and first-class error/reconnect UX start before feature expansion. A full terminal and native shell are staged conveniences, not the authority for chat execution.

## 5. Not in V1

Pi as a runtime; a replacement inference loop; universal context compaction; cross-provider KV caching; team collaboration; billing; plugin marketplace; general-purpose workflow canvas; automatic agent selection; automatic failover between hosts; CRDT collaborative editing; generic cloud sandbox platform; a complete IDE; automatic import of all T3 state; support for dozens of providers; native iOS app; claims of exactly-once external tool effects.

No headless desktop/GUI dependency is accepted for the execution core. Browser testing tools may require their own dependencies, isolated from the control plane.

## 6. Release criteria

Five active projects remain controllable from two clients under streaming and build load. Accepted messages remain discoverable after client/API restart. One conversation cannot acquire competing owners. Stale approvals and configuration changes do not resurrect work. Search and scrolling pass the declared fixture budgets. Recovery and backup restore have evidence. Every provider feature has a known capability status and pinned version.

The release may explicitly label a capability unsupported. It may not hide an unsupported capability behind a generic button that appears to work.

## 7. Scope-change rule

The user constraints are binding. Proposed implementation choices are reversible with an ADR and evidence. A new framework, runtime, provider, paid dependency or feature family is not a routine implementation detail. Record the reason, impact and approval requirement before changing scope.
