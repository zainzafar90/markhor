NO-GO

- **P1 — A saved flow blocks existing users.** [onboarding-gate.ts:36](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-gate.ts:36): `running` overrides chat evidence. If another device creates chats during setup, this device keeps reopening the modal. With a project, Done requires creating another chat to exit. **Fix:** distinguish explicit reruns from automatic setup; silently finish automatic setup when chats exist.

- **P1 — Add-machine instructions leave an exposed bearer token.** [onboarding-copy.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-copy.ts:21): redirecting into `hub.token` under umask `022` creates a readable credential in the working directory. The UI also omits transfer and deletion instructions. **Fix:** create the file with mode `0600`, describe secure transfer, and delete both temporary copies after registration.

- **P2 — Peer discovery can incorrectly start setup.** [onboarding-host.tsx:30](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-host.tsx:30): while `/v1/peers` is pending, only the empty current server contributes to `allChatsSettled`. Welcome and its chunk can load before discovering an existing peer’s chats. **Fix:** require settled peer discovery before deciding the workspace is fresh.

- **P2 — Archived chats do not prevent onboarding.** [onboarding-gate.ts:28](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-gate.ts:28): the supplied workspace index contains active chats only. An existing server whose chats are all archived therefore appears fresh. **Fix:** include archived history in the gate’s existence check.

- **P2 — Another tab can overwrite completion.** [onboarding-store.ts:29](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-store.ts:29): each tab caches its record without listening for storage changes. After tab A finishes, tab B can save an older running step over `done`, resurrecting setup on reload. **Fix:** synchronize tabs and reject stale progression after completion; reserve reopening for explicit restart.

- **P2 — Failed persistence is presented as completion.** [onboarding-store.ts:24](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-store.ts:24): `writeRecord()` failure is discarded. A refused finish appears successful in memory but reloads the previous running step. **Fix:** expose unsaved state with a visible reason and retry while keeping navigation usable.

- **P2 — Fresh-server terminal sign-in is unavailable.** [onboarding-index.ts:26](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-index.ts:26): onboarding requires no chats, but Sign in requires an existing chat ID. Even with terminal permission allowed, the intended first run only offers a host command, violating B4. **Fix:** create/reuse an idempotent setup terminal context on explicit Sign in, retaining the device permission check.

- **P2 — Disabled agents are counted as usable.** [onboarding-agents-model.ts:51](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-agents-model.ts:51): an installed, signed-in Claude reports Ready even when the server enables only Codex. Continue and Done imply Claude can run, while the enabled agent may remain signed out. **Fix:** distinguish installation readiness from server availability and explain disabled agents.

- **P2 — The scan hides the actual PATH repair.** [onboarding-agent-row.tsx:96](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-agent-row.tsx:96): an agent found outside the server’s PATH receives an install action, which suppresses its existing `fix` text. Users are directed to reinstall instead of correcting PATH. **Fix:** preserve the probe’s diagnostic and prioritize its PATH remedy.

- **P2 — Project discovery/import is missing.** [onboarding-project.tsx:71](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-project.tsx:71): the step offers folders and existing projects, with no session discovery, checklist, or “Import N projects.” Required B6 remains unimplemented despite its debt entry. **Fix:** connect discovery and folder deduplication to wave 2’s resend-safe import.

- **P2 — Start a chat does not switch to the chat view.** [app-shell.tsx:194](/Users/zainzafar/projects/fun/zenro/apps/web/src/shell/app-shell.tsx:194): rerunning setup from Agents or Usage creates/selects a conversation but leaves that view displayed. **Fix:** switch `showView` to `chat` before opening the created conversation.

- **P2 — Unknown projects become “None yet.”** [onboarding-index.ts:13](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-index.ts:13): pending or failed project reads become an empty list. Done can claim no project exists and offer creation despite existing projects. **Fix:** preserve pending/error states and provide retry instead of manufacturing emptiness, as ENGINEERING.md requires.

- **P3 — Setup does not isolate capture-phase shortcuts.** [onboarding-flow.tsx:110](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-flow.tsx:110): stopping propagation during bubbling cannot prevent the window capture handler from processing Ctrl+Tab and switching chats behind the modal. **Fix:** suspend global chat shortcuts while setup owns focus.

- **P3 — S57 does not prove rows exist on arrival.** [scenario-onboarding.ts:84](/Users/zainzafar/projects/fun/zenro/tools/bench/src/scenario-onboarding.ts:84): the benchmark waits for rows before counting them. Arriving at Agents with an empty list can still pass. **Fix:** assert rows immediately upon step arrival and measure eventual scan completion separately.

Confidence: **94%**, based on source tracing and read-only reproductions. **112 focused tests passed**; web and benchmark typecheck, lint, formatting, and diff checks passed. Reduced motion has a global override; terminal-off sign-in remains blocked. Browser verification, S57, and a fresh build were not run. No files changed.

