# UX and interaction specification

## 1. Design direction

T3 supplies the user's preferred conversation-oriented interaction model. Codex supplies the visual quality target the user values. These are user preferences, not a universal ranking. Build original UI assets/components; do not blindly clone branding or assume feature parity.

The initial shell must already have the intended hierarchy, typography, spacing and state treatment. A reliable engine behind a temporary terminal grid is not the finished product. Conversely, polished animation cannot substitute for correct execution state.

## 2. Desktop layout

A compact left rail contains environment selection, standalone chats, projects and an attention-oriented session list. The central area is a readable transcript with a stable composer. A contextual right pane shows diff, file, artifact, review or diagnostics. Avoid permanent split panes that make every conversation cramped.

Header: title, harness/model, environment, optional workspace and precise run/connection status. Provider identity is never hidden behind a generic “AI” label. The active command's actual model remains visible even when the next queued command uses another model.

Sessions requiring approval or recovery are easy to find. Pin/archive is explicit and independent of execution. No default inactivity-based settle/unsettle lifecycle. Closing a view does not archive or stop its session.

## 3. Composer

Idle: Send creates a durable command. Running: Queue next is the default with a visible queue. Steer and interrupt are distinct actions, shown only where supported. The queue shows order, origin device, model/config snapshot, waiting reason and edit/cancel controls.

States are literal: Draft; Sending; Queued; Starting; Running; Waiting for approval; Stopping; Interrupted; Outcome unknown; Completed; Failed. Connection status is a separate indicator. No endless Working badge after the provider has exited.

Model/permission changes show whether they apply to future messages or an editable queued item. A stale edit opens a small conflict comparison; it must not overwrite a newer remote choice silently.

## 4. Transcript

Readable assistant text, compact collapsible tool activity, meaningful file/diff links and explicit user/agent/run boundaries. Native compaction is annotated only when observed. Display history remains available even if the provider compacted its own context. Do not imply all historical text is currently in the model prompt.

Support historical search, jump-to-result, copy, selection, stable scroll, expand/collapse and bounded loading. Copying a long code block must retrieve the complete underlying content, not only rendered viewport lines. Streamed updates should not steal scroll when reading older content.

## 5. Mobile

Reuse the same conversation and queue semantics. Navigation is one primary pane at a time: session list, chat, then a focused diff/approval/artifact view. The composer remains usable with the keyboard open and safe-area insets. Large review content supports horizontal code navigation without breaking the whole page layout.

Mobile P0: view ongoing work, send/queue, answer approvals/questions, stop a run, inspect recovery and open a lightweight diff. Offline drafts are visibly unsent. Mobile notifications may follow after transport/security gates; they are not required to maintain execution or state.

A sleeping mobile browser does not pause the server. Reopening it replays committed changes and resolves stale queue/approval views.

## 6. Projectless conversations

Show “No project · Remote scratch” or the corresponding local environment. Give the session its own scratch directory. Display generated files under that conversation. Repository access requires an explicit attachment/selection and permission path.

Attaching a repository to an existing conversation cannot silently change a running provider's cwd. Prefer an explicit new binding or fork/handoff with provenance when required by the native interface.

## 7. Artifacts and previews

V1 supports actual outputs: Markdown/text, images, file/diff views, structured review findings and sandboxed HTML. Live app previews proxy explicitly selected private ports under a separate origin. Every artifact records its producer conversation, native/app run reference, workspace, source path or URL, version/content hash and generation time.

Do not depend on a proprietary Claude artifact publishing feature. Do not claim an interactive browser preview is the same thing as a provider-hosted shareable artifact. Our registry stores the outputs we can actually observe and provenance we can establish.

Artifact paths are validated within allowed roots. Previewing generated HTML must not expose app cookies, control APIs, filesystem access or provider credentials. Network access is disabled by default for standalone artifacts and explicitly handled for live dev previews.

## 8. Recovery interface

Explain the situation in one sentence before controls: “The connection was lost; the agent is still running remotely,” “The native process exited; queued messages are paused,” or “The command may have run; inspect before retrying.” Only use these statements when supported by current evidence.

Actions are targeted: reconnect view; inspect; resume native session; create handoff; stop; dismiss resolved notice. Show a concise diagnostic ID plus expandable technical details. Do not hide a duplicate native binding behind a cosmetic merge of chat bubbles.

## 9. Review workflow

A review targets an immutable patch/commit identity. Findings link to the inspected revision. If implementation changes meanwhile, mark findings as potentially stale. Review is not permission to edit the implementation worktree. An explicit Apply fixes action submits a new bounded implementation command.

## 10. UX acceptance

Test with keyboard-only desktop navigation, screen-reader labels for changing status/approvals, reduced motion, long wrapped titles, narrow phone viewports and five active sessions. Approvals and interrupt controls cannot depend solely on color or hover. Keep focus stable during streaming and recover it after reconnect.
