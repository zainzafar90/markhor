# Wave 3: Message actions (time, retry, edit, copy, bookmark, fork)

2026-10-25. Behaviour spec. Sources: Claude desktop app screenshot (Zain, 2026-10-25, in
[ux ideas](../research/2026-10-25-ux-ideas-from-usage.md)), T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7.

## Goal
Under each sent message is a quiet row: when it was sent ("just now"), Retry, Edit, Copy and Bookmark, like the Claude desktop app. Under each finished reply: Copy and Fork from here. Retry and Edit are built on [rewind](2026-10-25-wave-3-rewind-fork.md). Bookmarks show as marks on the existing timeline minimap.

## Behaviours

B1 (Must). Each sent user message shows a relative time: "just now" (under 1 min), "4 min", "14:03" (today), "Yesterday 14:03", "12 Oct". Hover or long-press shows the full date and time. One shared minute tick drives every visible row; rows have no timers of their own.
Source: Claude app. Zeron shows a timestamp per row (`comet/crates/ui/src/transcript.rs:7695-7750`). The time comes from `receipts.accepted_at` (`crates/server/src/store/store-schema.rs:58`). The user block has no time today (`crates/contract/src/block.rs:36-40`), so it needs a `sent_at` field (a contract change).

B2 (Must). On desktop the row shows on hover or keyboard focus of the message. It is always shown for the latest user message. On phone, a tap on the bubble shows it. Showing it never shifts layout: the space is reserved, or the row overlays the gap under the bubble.
Source: Claude app. Markhor's bubble today has only status and recovery actions (`apps/web/src/transcript/user-message.tsx:36-110`).

B3 (Must). Copy on a user message copies the raw text. Copy on a reply copies the reply's Markdown source. Both show a short "Copied". Code-block copy stays as it is.
Source: Zeron "Copy message" (`comet/crates/ui/src/transcript.rs:7695-7750`, `assistant_copy_text` `:1285`). Markhor code-block copy (`apps/web/src/markdown/markdown-copy.ts`).

B4 (Must). Retry re-runs a turn: rewind to before it, then send the same text as a new command. On the latest turn it is one click. On an earlier turn a confirm says "This hides the 3 turns after it" and shows the files choice (B6). Retry is offered on done, failed and stopped turns.
Source: T3 has no retry (not found in code). Its "Edit from here" rewinds and puts the text back in the composer (`t3code/apps/web/src/components/chat/chatViewSend.ts:156-260`). The resend reuses `sendRecoveredAgain` (`apps/web/src/transcript/recovery-send-again.ts`). Note: `user-message.tsx:60-68` has an inline copy of that logic, which should be merged.

B5 (Must). Edit turns the bubble into an editable box in place, with Cancel and Send. Esc cancels. Cmd/Ctrl+Enter sends. Send rewinds to before the turn and sends the edited text. The main composer draft is never touched. An empty edit can't be sent.
Source: Claude app edits in place. T3 appends the old text to the composer draft (`chatViewSend.ts:221-250`), which mixes it with whatever the user was typing.

B6 (Must). Retry and Edit default to "Rewind chat and files" when the checkpoint is ready. The confirm has a "Keep current files" toggle. When files can't be restored, it says why and goes on with chat only. On the latest turn with no file changes, there is no confirm.
Source: Markhor (default to decide, see open questions in the [index](2026-10-25-wave-3-specs.md)).

B7 (Must). Disabled actions say why on hover or tap:
- "Stop the run first" while a run is active.
- "Not connected" when offline.
- "This agent can't go back yet" (pi, rewind B9).
- Queued messages keep their own queue edit (`crates/server/src/queue/queue-claim.rs:44-47`).
- `dispatch_unknown` keeps Mark done / Send again / Cancel (`user-message.tsx:76-100`).

B8 (Must). Bookmark toggles a mark on a turn. It is stored on the server, so every device sees it. The minimap draws bookmarked turns in a distinct shade. A grouped mark that contains a bookmark shows it. Clicking it jumps as today.
Source: Markhor. Neither reference has message bookmarks: Zeron's "bookmark" is device-local PR bookmarks (`comet/crates/ui/src/settings.rs:1223`); T3 has none. Minimap today: marks come only from `kind='user_text'` (`crates/server/src/timeline/timeline-turns.rs:13-14`), groups are `{ordinal, turns}` (`timeline-turns.rs:24-36`), and the web reader is a strict field list (`apps/web/src/contract/timeline-contract.ts:27`), so a `bookmarked` flag is a server and web contract change.

B9 (Must). A finished turn's last reply has Copy and "Fork from here" (rewind B10). Fork is hidden on running, rewound and failed-before-reply turns.
Source: T3 "Fork from this response" in the reply meta (`t3code/apps/web/src/components/chat/TimelineAssistantRows.tsx:80-121`).

B10 (Should). Bookmarks are listed in the palette ("Bookmarks in this chat" and across chats, newest first). Keys jump to the next and previous bookmark. Find (wave 2) ticks and bookmark marks can both show on the strip, and the current find tick wins.

B11 (Should). Rows of rewound (hidden) turns, when shown, offer only Copy and Bookmark.

B12 (Should). Retry on a failed turn whose failure was "usage limit" says when the limit resets (from the usage page data) before sending.

B13 (Later). Keep versions of an edited message and page them with ‹ 1/2 › like claude.ai. Bookmark notes. Bookmarks on replies.

## Markhor today
- `UserMessage` renders the bubble, a status chip, `RecoveryNote` and the unknown-dispatch actions (`apps/web/src/transcript/user-message.tsx:22-152`).
- The minimap is complete for user turns: `GET /conversations/{id}/turns?slots=` with `MAX_SLOTS = 400` (`timeline-turns.rs:11`; route `crates/server/src/http/http-router.rs:70`), a client strip with `data-hit` for find (`apps/web/src/timeline/timeline-strip.tsx:64-125`), and `SLOT_PX = 6` (`apps/web/src/timeline/timeline-groups.ts:4-9`).
- Conversation-level marks exist (seen, pin, snooze; `crates/server/src/store/store-schema-marks.rs`). Message bookmarks are new: a small table keyed by conversation and the user block's ordinal.

## Edge cases
- Two devices: a bookmark on one device shows on the other through a journal event. Retry from two devices at once: the second gets `rewind_stale` (rewind B7) and nothing is sent twice.
- Offline: Copy works. Time keeps updating. Bookmark, Retry, Edit and Fork are disabled.
- Crash between the rewind and the resend in Retry: the rewind is done and the cut is stored. The text is put back in the inline edit box with "Not sent: send again". It is never sent twice and never lost.
- Phone: no hover. Tapping the bubble shows the row. Tap targets are at least 44 px. Edit uses the full-width box above the keyboard.
- VPS vs Mac: no difference.
- Long messages: Edit opens a box that grows to 50% of the view, then scrolls.
- 50,000-message chat: rows exist only for mounted messages (the transcript is virtualised, `apps/web/src/transcript/use-transcript-scroll.ts:67-73`). Bookmarks ride on the minimap's 400 groups.
- Clock skew between server and device: times come from the server and are shown relative to the device clock, with the difference corrected once from the `Date` header.

## Performance budget (S21)
| What | Target | How measured |
| --- | --- | --- |
| Action rows re-rendered per streamed token | 0 | S3 run with the render counter in mock mode |
| Minute tick | ≤ 1 render of visible rows per minute, no long task | Render counter over 3 min |
| Bookmark click to minimap mark painted | p95 ≤ 100 ms | S21, frame-aligned like S7 |
| Minimap DOM with bookmarks on the 50k chat | ≤ 400 marks (S14 unchanged) | S14 node count |
| Hover reveal | ≤ 16 ms, CSS only | Trace |

## Their bugs to avoid
- T3 puts the edited text into the shared composer draft (`chatViewSend.ts:221-250`). Lesson: B5, edit in place.
- T3 blocks rewind while composer attachments are pending (`chatViewSend.ts:186-188`), which confuses an unrelated draft with the edit. Lesson: the inline edit has its own state.
- Zeron's only retry is delivery retry (`comet/crates/ui/src/transcript.rs:7143-7165`). Lesson: name ours "Retry" for re-running a turn. Markhor's dispatch-unknown "Send again" keeps its own label.

## Left out on purpose
Message versions and branches (B13), reactions and thumbs, "copy as image", and share links. None was asked for. Versions need a tree model that rewind's fold already covers.

## Hard constraints
- Retry and Edit never send without a completed rewind. A rewind never sends on its own.
- The row and the minute tick must not subscribe to stream events.
- Contract changes (`sent_at` on the user block, `bookmarked` on turn groups, bookmark commands and events) go through the integrator.
- Each component is under 200 lines: `message-action-row.tsx`, `message-edit-box.tsx`, `bookmark-*`.

## Acceptance checklist
- [ ] Times read "just now", then minutes, and update with one shared tick (B1).
- [ ] The row shows on hover and focus, always on the latest message, on tap on phone, with no layout shift (B2).
- [ ] Copy gives raw user text and reply Markdown (B3).
- [ ] Retry on the last turn rewinds and resends; on an earlier turn it confirms with the turn count (B4).
- [ ] Edit is in place, keeps the main draft, and sends after a rewind (B5).
- [ ] The files default and toggle work; files-impossible says why (B6).
- [ ] Disabled reasons show (B7).
- [ ] A bookmark syncs to a second device and shows on the minimap, also inside a group (B8).
- [ ] Fork from here appears only on finished replies (B9).
- [ ] The S21 gates pass; S3 and S14 don't regress.

## Not verified
- The Claude desktop app's exact behaviour beyond the screenshot: whether its Retry restores files, and how its Edit shows versions.
- Whether one minute tick is fine for battery on phone (it should be, since it is one timer).
