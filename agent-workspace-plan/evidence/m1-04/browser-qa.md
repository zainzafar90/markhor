# Browser QA observed by the local coordinator

Source checkpoint: `3109acae946846e09d2d850bc0918445797e807f`, `phase/m1`.
Observed on 2026-10-23, approximately 21:08–21:17 UTC, through the in-app
browser's supported UI controls. This is a transcription of captured UI and
fixture-control observations, not a new test run or a raw browser trace.

The app used the real Rust intake API and SQLite database. Only transport
faults and the second device principal were simulated. Environment:
`env-browser-fixture-1792789668-98942`; conversation: `conv-browser`.
Web `127.0.0.1:4173/#intake`; direct API `:7410`; fault proxy `:7411`;
fixture control `:7412`. No provider runner or native dispatch was involved.

## Observed cases

| Case | Observed result |
|---|---|
| Normal send | `web-28680fe1-1a22-4a43-a1dc-f92647e486b4`: HTTP 201, position 1. UI said stored, not run. |
| Lost reply after commit | `web-ffa87749-06d6-4411-ad3f-3e4a2a0ce873`: the server returned 201 at position 2, then the proxy dropped the reply **after commit**. UI retained the full ID as unconfirmed without Hide. Explicit Retry returned 200, replayed, at position 2. Both replies had receipt SHA-256 `44619916600af9e7eb46403e5615305ca0af5b2c3d2ca661fa865bbe937370ee`. |
| Changed payload under one ID | `web-ca16a35a-57ef-4eb4-8c69-d9440c5dd93c`: the fixture's phone principal stored a different payload first at position 3. Browser POST returned 409. UI kept the original local text and said “ID conflict · not resent”; queue row 3 said “Sent from another device”. The browser GET-mismatch path was not exercised in this case; Node tests cover it. |
| Reload during a stalled reply | `web-27919e9d-43ff-454b-8c18-cecf252382a3`: server committed position 4, with its reply held for 20 seconds and then dropped. Reload retained the pending ID and unsent draft, cleared the token, and disabled send until connection. Explicit Connect reconciled with GET 200, replayed, position 4. The control log contained only one POST for this ID. POST and GET receipt SHA-256 both `78de789d83c370c9af8736849deb537dbf5da94795ec0622e77e7ba614fdedbe`. |
| Concurrent distinct appends | The fixture raced phone `fixture-phone-1792789847529` with browser `web-680d6b0b-b416-4a91-9c6a-0db10424a1c3`. Both got 201, at positions 5 and 6 respectively. UI showed the server's order, with the phone row marked as another device. |
| Slow reply | `web-6e8bf8a7-e5de-4679-9296-6ae939696a41`: Sending was visible before the four-second delayed reply; it later showed Stored at position 7. |
| Disconnected reload | `web-92e47453-4c7c-4edb-bffd-8c08301e770d` first failed before forwarding and stayed unconfirmed. With all new proxy requests closed, Refresh retained queue positions 1–7 with an explicit stale timestamp. Reload retained this pending ID and draft “QA offline draft stays local”; token was empty and Queue disabled. An offline Connect failed to identify the environment. |
| Explicit reconnect and recovery | POST count remained **8** before reload, after offline Connect, and after reconnection. Connect only queried the pending ID: GET 404 left it unconfirmed, saying an earlier send could still arrive. The draft was unchanged. Explicit Queue created `web-407b41d8-6d49-4c7d-8112-5d203dc3ea40` at position 8. Explicit Retry stored the original pending ID at position 9. No automatic POST was observed. |
| Late reply after target switch | `web-67d60a3a-f0fa-4b9a-85bb-2a6a7f6d5308` was sent through the four-second delay. The coordinator switched from proxy `:7411` to direct `:7410` while it was in flight. After the old reply, the direct target's local Sent region remained empty. Switching back restored the original target's stored receipt at position 10. |
| Keyboard send | From the filled composer, Tab focused the Queue button and Enter submitted `web-be92f5a8-8883-4a9e-9e4d-99249b057dad`, HTTP 201 at position 11. |
| Final projection | Queue positions 1–11 were strictly ascending and all said Queued. The UI explicitly explained that stored/waiting means neither running nor completed and no runner is connected. |
| Console capture | The final captured tab's warn/error log, limit 100, returned `[]`. This is a bounded capture, not proof about unlimited historical console output. |

## Screenshots and limits

Desktop screenshots were captured and rendered in the coordinator conversation
for stored intake, an unconfirmed lost reply, stale queue during disconnect,
offline reload with draft/pending identity, and the final stored state.
The available screenshot API returned image bytes for tool rendering; no
supported export to a local file was available. This packet does not claim
repository screenshot files.

Mobile layout is **unverified**. The supported viewport call requested
390×844, but the DOM and screenshot remained 1280 pixels wide
(clientWidth=1280, scrollWidth=1280, main width=1030). The override was reset.
This is a tooling limitation, not a demonstrated mobile pass or layout defect.

The disconnect control closes new loopback proxy requests, including OPTIONS
and GET. It does not disconnect the OS, direct API, control page, physical phone,
or an already delayed in-flight response. Two fixture principals on one Mac
are not two physical devices. Full T08/T20/T25/T29/T38 and native-session
acceptance remain unpassed.

## Cleanup and provenance

The coordinator launched the existing fixture executable linked by Claude's
sandboxed build, and Vite, using sanitized process environments. Cargo was not
rerun outside Claude's sandbox. Fixture PID 98942 and Vite PID 99970 were
stopped with Ctrl-C and confirmed absent; listener inspection of ports 4173,
7410, 7411 and 7412 returned no listeners. Temporary browser tabs 2 and 3 closed.

The ignored fixture database was retained at
`crates/intake/target/test-results/browser-fixture-1792789668-98942/intake.sqlite3`.
It contains synthetic inputs only; it is not part of this Git evidence packet.
No implementation source was changed during the coordinator's evidence pass.

Subsequent Sol review found a P2 in malformed persisted accepted-receipt
validation. These normal/transport UI observations did not exercise that path.
Acceptance is held; see [review](review-3109aca.md). No runtime reproduction
or source repair was performed for this evidence-only update.
