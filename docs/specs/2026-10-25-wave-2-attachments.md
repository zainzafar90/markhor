# Wave 2: Attachments

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Let the user add images and files to a message (paste, drag, pick, screenshot). The agent gets them natively.
The transcript shows them after reload and on every device.

## Behaviours

**B1 Add by paste, drag-drop or picker (Must).** All three work on desktop. Picker works on phone (camera roll, camera, Files).
Source: T3 `t3code/apps/web/src/components/chat/useComposerAttachmentIntake.ts:233,433` (paste and file intake). Zeron `comet/crates/ui/src/attachments.rs:1-9` (staging). Markhor: none.

**B2 Staged tiles before send (Must).** Each file shows as a tile with a thumbnail (image) or name and size (file), and a remove button. Send is blocked while any tile is still uploading.
Source: Zeron `comet/docs/appshots.md` "Presentation and delivery" (docs). T3 `t3code/apps/web/src/components/chat/useComposerAttachmentIntake.ts:57` (docs comment: chips, confirm before removing a referenced image).

**B3 Attachment-only send (Must).** A message with files and no text can be sent. The agent gets a short fixed body such as "See the attached image(s)." so it is never empty.
Source: Zeron `comet/crates/ui/src/attachments.rs:46-60` (`ATTACHMENT_ONLY_TEXT`). Markhor: `queue_next` rejects empty text, `crates/server/src/command/command-target.rs:24`.

**B4 Limits, checked on the client and again on the server (Must).**

| Limit | Value | Source |
| --- | --- | --- |
| Files per message | 100 | T3 `t3code/packages/contracts/src/chatAttachment.ts:14` |
| One image | 10 MiB | T3 `t3code/packages/contracts/src/chatAttachment.ts:15` |
| One file | 50 MiB | T3 `t3code/packages/contracts/src/chatAttachment.ts:17` |
| All images in a message | 80 MiB | T3 `t3code/packages/contracts/src/chatAttachment.ts:16` |
| One attachment | 24 MiB | Zeron `comet/crates/ui/src/attachments.rs:31` |
| Message text | 120,000 chars | T3 `t3code/packages/contracts/src/chatAttachment.ts:13` |

Markhor picks: 20 files, 10 MiB per image, 25 MiB per file, 50 MiB per message (Markhor). Over a limit: refuse that file with a visible reason, keep the rest.

**B5 Types (Must).** Images: PNG, JPEG, GIF, WebP. Any other file type is allowed as a file. T3 allows exactly these four images (`t3code/packages/contracts/src/chatAttachment.ts:18-23`); Claude's adapter accepts the same four (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:1843-1848`).

**B6 HEIC and HEIF to JPEG on the client (Must for phone).** iPhone photos arrive as HEIC. Convert in the browser before upload. Refuse huge images before decoding (T3 caps at 64M pixels and reads only the first 1 MiB of metadata). Also detect HEIC by file extension, because Finder drags omit the type.
Source: T3 `t3code/apps/web/src/lib/imageCompression.ts:15-20,43-50,461-475`. Zeron: not found in code.

**B7 Large paste becomes a file (Should).** Pasted text over a threshold becomes a text-file attachment, so the composer stays fast. Holding a modifier pastes it inline. If it is too big even as a file, show an error and keep the text.
Source: T3 `t3code/apps/web/src/components/chat/useComposerAttachmentIntake.ts:362-433`. The threshold number was not found (see Not verified). Markhor: pick 20,000 chars, measure.

**B8 Window and app screenshots, "appshots" (Should).** A global shortcut captures the frontmost app window and stages it as an image tile. Never sends on its own. The user reviews and sends. Optional window text (accessibility) rides as agent context, not as visible message text. Needs a desktop shell. A browser-only Markhor cannot do it.
Source: Zeron `comet/docs/appshots.md` (docs); `comet/crates/ui/src/appshots.rs:1,55`. T3 "SnapShot" holds accessibility trees: `t3code/packages/contracts/src/chatAttachment.ts:44-71`; the capture UI is `t3code/apps/web/src/routes/settings.snap-shot.tsx`. Capture code in `apps/desktop` was not found.

**B9 Browser-side capture for a remote server (Must if B8 ships).** Capture always happens on the machine the user sits at, then uploads like any file. It is never captured on the server. A server on a VPS cannot see the user's screen.
Source: T3 issue pingdotgg/t3code#11404 (capture fails through a VPS port tunnel). Zeron: capture is a viewer-side concern, `comet/docs/appshots.md` "Capture and settings belong to the viewer's UI" (docs).

**B10 Server stores the bytes (Must).** The server saves each upload on its own disk and the message holds only a reference (id, name, type, size, image dimensions). Bytes are never inside the command or the event journal. Server owns durability.
Source: T3 `t3code/apps/server/src/attachmentStore.ts:160-200`, state dir `t3code/apps/server/src/config.ts:134`. Zeron: files stay on the chat's host, none mirrored elsewhere, `comet/crates/engine/src/uploads.rs:1-14`. Markhor: `blobs` table holds text only, `crates/server/src/store/store-schema.rs:105`.

**B11 Upload is separate from send, in chunks, resumable (Must).** The file goes up first and gets an id. The send then carries ids. A failed or interrupted upload retries from the missing chunk. Unfinished uploads are deleted after 1 hour, unclaimed finished uploads after 24 hours.
Source: Zeron chunks, retries and 3 in flight, `comet/crates/ui/src/attachments.rs:33-39,455-491`; staged chunks survive restart, `comet/crates/engine/src/uploads.rs:5-9`. T3 `t3code/apps/server/src/attachmentStore.ts:29-30` (24 h pending, 1 h partial). Markhor: none.

**B12 Send stays safe with attachments (Must).** The browser outbox rule holds: a send is never lost and never sent twice. The send record keeps attachment ids, not bytes. Same `command_id` replays to the same result. Fingerprint includes the attachment ids, so the same text with a different file is a conflict, not a replay.
Source: Markhor `apps/web/src/send/send-record.ts:3-9` (record has only text and model), `crates/contract/src/command.rs:46-76` (fingerprint is text, model, run).

**B13 Native pass-through (Must).** Images go to each agent as real images, not as a path in the text. Other files go as a saved path the agent can open.

| Agent | How Markhor sends the user turn today | Native image input |
| --- | --- | --- |
| Claude Code | stream-json `content` is a string, `crates/adapter-claude/src/wire.rs:155-157` | stream-json takes content blocks (T3 builds them, `t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:1840`) |
| Codex | `turn/start` input has one text item, `crates/adapter-codex/src/wire.rs:131` | schema has `image` and `localImage` items, `t3code/packages/effect-codex-app-server/src/_generated/schema.gen.ts:28969-28980` |
| OpenCode | `POST .../prompt` with `{text, delivery}`, `crates/adapter-opencode/src/api.rs:144-145` | T3 sends file parts, `t3code/packages/provider-opencode/src/server/adapter.ts:2794-2800` |
| pi | RPC `prompt` with `message`, `crates/adapter-pi/src/wire.rs:60` | T3 sends `images` with base64, `t3code/packages/provider-pi/src/server/adapter.ts:2303-2320` |

Non-image files: append the saved path as text (T3 pi `t3code/packages/provider-pi/src/server/adapter.ts:2316`, Zeron `comet/crates/ui/src/attachments.rs:110-124`).

**B14 Agent or model cannot take images (Must).** If the chosen model lacks image input, the composer says so before send and offers: remove images, or send them as saved paths. Never drop an image silently. Codex lists input modalities per model (`t3code/packages/effect-codex-app-server/src/_generated/schema.gen.ts:7130`). For the others, treat unknown as "unknown", show a quiet note, and still send.
Source: Zeron has no such check, not found in code (`rg "supports_image|vision"` found nothing). T3 shows the same gap in pingdotgg/t3code#16144 (OpenCode got only a path, no image). Markhor.

**B15 Transcript shows them (Must).** The user message shows image thumbnails (click to open full size) and file chips with name and size. Thumbnails are small server-made copies so scrolling stays smooth. Full image loads only on open.
Source: Zeron `comet/docs/appshots.md` "Presentation" (docs); image cache `comet/crates/ui/src/attachments.rs:11-15`. Markhor: `apps/web/src/transcript/user-message.tsx` shows text only.

**B16 Same view after reload and on another device (Must).** The message block carries the attachment list, so any client rebuilds it. Image URLs need the same auth as the API. No guessable public links.
Source: Zeron stored refs inside message text and re-read from the host, `comet/crates/ui/src/attachments.rs:6-10` (a text trick; Markhor should use structured data instead). T3 signed short-lived URLs, `chatAttachment`-adjacent `t3code/packages/contracts/src/assets.ts:63-85` (10 min upload URL, `:86`).

**B17 History import (Should).** Opening an old agent session that holds images shows them as "image (not available)" tiles rather than nothing or an error. Markhor.

**B18 Draft keeps attachments (Should).** Switching chats or reloading keeps staged tiles as long as their uploads finished. Source: Zeron `comet/crates/ui/src/attachments.rs:62-72` (restore for edit); T3 stash is server-authoritative work in progress, pingdotgg/t3code#7626. Markhor: `apps/web/src/composer/composer-draft.ts` stores text only.

**B19 Remove and delete (Should).** Removing a tile before send deletes the upload. Deleting a chat deletes its attachments. Source: T3 `t3code/apps/server/src/assets/AttachmentUpload.ts:224` (`deletePendingAttachment`). Markhor: worktree/conversation delete code does not touch files.

**B20 Accessibility (Must).** Tiles have names, remove buttons have labels, drop zone has a keyboard path (the picker button). Zeron lists focus and accessible names for its setup controls, `comet/docs/appshots.md` (docs).

## Markhor today
- Text only. Composer files: `apps/web/src/composer/composer.tsx`, `composer-send.ts` (`sendChatMessage(session, store, text, model)`), `composer-draft.ts`. No paste, drop or file input in the composer.
- Outbox record is `{command_id, conversation_id, kind, text, model}`, strict reader rejects extra fields: `apps/web/src/send/send-record.ts:3-34`.
- Contract: `SubmitCommand` has `text` and `settings.model` only, `deny_unknown_fields`: `crates/contract/src/command.rs:30-43`. User block is `UserText {text, status, recovery}`: `crates/contract/src/block.rs:36-40`.
- No upload route; routes are in `crates/server/src/http/`. No body-size limit setting found. `blobs` is text, immutable, per conversation: `store-schema.rs:105-111`.
- Adapters send plain text (table in B13).
- Missing: everything in B1 to B20.

## Edge cases
- **Offline:** can stage files and write the send. Uploads wait. The send stays in the outbox with its attachment ids pending and goes out once uploads finish and the server is back. Show "waiting to upload", never "sent".
- **Server crash or restart mid-upload:** staged chunks survive (as in Zeron `comet/crates/engine/src/uploads.rs:5-9`). The client asks which chunks exist and sends the rest. A finished upload survives restart.
- **Server restart after send accepted, before the agent starts:** the turn still gets its files; the dispatch reads attachments from disk by id.
- **Browser crash or reload before send:** outbox record holds ids. Uploads that completed are reused. Ones that did not are shown as "upload lost, re-add" on that send; the text is kept. No silent drop.
- **Upload never claimed (user abandons draft):** deleted after 24 h (B11).
- **Send retried after timeout:** same `command_id`, same attachment ids, same result (B12). A deleted/expired attachment id gives an explicit error, not a send without the file.
- **Phone:** picker offers camera roll and camera. iOS Safari paste of an image is a clipboard file and may arrive without a name, so name it `image-<time>.png`. HEIC converts (B6). Conversion of a 12 MP photo must not freeze typing (see budget). Bytes in memory stay bounded: process one image at a time.
- **Two devices on one chat:** staged tiles are per device and not shared. After send, both devices show the same thumbnails (B16). The second device does not download full images until opened.
- **Large inputs:** 100-MiB total, many files, or a 60 MP image: refuse with the reason before decode. Never decode in the main thread without a size check.
- **Remote VPS server, browser on a Mac:** screenshots are taken on the Mac and uploaded (B9). Files the user means by path ("this file on my Mac") are not reachable by the server. The picker uploads bytes, always.
- **Agent that cannot take images:** B14.
- **Duplicate file added twice:** allowed. Each is its own attachment.
- **Wrong type claimed:** server sniffs the first bytes and rejects an image whose bytes are not an image. Serves with a fixed safe type and `nosniff`. SVG is a file, never an inline image (script risk).

## Performance budget

| What | Target | How measured |
| --- | --- | --- |
| Add a 3 MB image to tile visible | <= 100 ms (thumbnail from the file, no upload wait) | new gate S10a: Playwright, paste a fixture PNG, time to tile paint |
| HEIC 12 MP to JPEG on phone | <= 1500 ms and no long task > 50 ms on main thread | new gate S10b: iPhone Safari run; conversion in a worker |
| Typing latency with 10 tiles staged | no frame > 16 ms added | S8-style frame probe in `tools/bench/src` |
| Upload throughput on local network | >= 20 MiB/s, 10 MiB image in <= 1 s | new gate S10c: upload 10 MiB, time to id |
| Send with 3 images, ack | <= 150 ms after uploads done | new gate S10d on top of existing outbox timing |
| Transcript with 200 image messages | S2 holds: avg scroll >= 55 FPS, no long task > 50 ms | existing S2 with seeded thumbnails |
| Warm chat switch with images | S1 p95 <= 100 ms and S7 p95 <= 16 ms still pass | existing S1, S7 (baseline 17.8 ms and 8.6 ms, `docs/perf/2026-10-25-full.md`) |
| First page size with thumbnails | <= 256 KiB (URLs only, no bytes) | existing S1 first page size gate (193.0 KiB now) |
| Server RSS during a 50 MiB upload | stays <= 250 MiB; stream to disk, never hold whole file | S3 RSS gate plus new upload run |
| Thumbnail bytes | <= 30 KiB each, 320 px longest side | new unit check |
| Heap after viewing 100 thumbnails | counted in the 16 MiB cache cap (S3, S4 heap growth gates) | existing S3, S4 |

## Their bugs to avoid
- pingdotgg/t3code#16144: OpenCode got only a path, not the image. Lesson: test native image input per agent with a real image (B13).
- pingdotgg/t3code#16985: pasted text dropped when an image paste follows within about 300 ms. Lesson: handle each paste event on its own, never share one in-flight slot.
- pingdotgg/t3code#17718 (closed): Android keyboard image paste ignored. Lesson: also read images from `input` events and drag data, not only `paste`.
- pingdotgg/t3code#11404: capture fails through a tunnel. Lesson: B9.
- pingdotgg/t3code#17422: mobile composer stopped saving text, send stayed disabled. Lesson: never let a staging error disable the whole composer.
- pingdotgg/t3code#7626: stash is not shared across clients. Lesson: decide early that staged tiles are per device (see edge cases).
- Zeron stores attachment paths inside message text and parses them back, `comet/crates/ui/src/attachments.rs:6-10,127-135`. A user can type that text. Lesson: structured attachment list, never parsed from text.
- Zeron passes images only as local paths in text (`comet/crates/ui/src/attachments.rs:110-124`), so the agent must run a tool to see the image. Lesson: B13.
- Zeron: no check for image-incapable models (not found). Lesson: B14.
- GitHub issue search for zeronsh/comet "attachment" returned no hits; the repo's open issues are UI items (e.g. #1021).

## Hard constraints
- Native Claude Code, Codex, OpenCode and pi only. Pass images through each agent's own input, keep native login and sessions (AGENTS.md safety).
- Server owns durability. Bytes on server disk; a send is not "accepted" until its attachment ids resolve.
- Same auth on upload and download as the rest of the API. Path inputs sanitised; no user-given file name is ever used as a path.
- Contract change is the integrator's job (AGENTS.md): `SubmitCommand`, `UserText` and the send record all need an attachment list.
- Offline rule: a send is never lost and never sent twice (B12).
- HEIC conversion must run in the browser; the server stays free of image-decoding dependencies. Any new browser dependency (HEIC decoder) must load on demand, only when a HEIC file is added, so the main bundle does not grow.
- 200-line file limit; files named by domain (`attachment-upload.*`, `attachment-store.*`).

## Acceptance checklist
- [ ] Paste, drag-drop and picker each add a tile on desktop; picker works on iPhone Safari (B1, B2).
- [ ] Image-only send works and reaches the agent with the fixed body (B3).
- [ ] Each limit in B4 refuses with a visible reason; server rejects what a modified client sends.
- [ ] HEIC from an iPhone arrives as JPEG; a 100 MP HEIC is refused before decode (B6).
- [ ] 50,000-char paste becomes a file; modifier-paste stays inline (B7).
- [ ] Real image reaches Claude Code, Codex, OpenCode and pi and the agent describes it (B13). Run by Zain; no live prompt without OK.
- [ ] Image-incapable model shows a notice and an option before send (B14).
- [ ] After reload, and on a second browser, thumbnails and chips match (B15, B16).
- [ ] Kill the server mid-upload: the upload resumes; kill the browser after send: no loss, no duplicate (B11, B12).
- [ ] Same `command_id` with a changed attachment list returns a conflict (B12).
- [ ] Abandoned uploads are gone after 24 h; removed tile deletes its upload; chat delete removes files (B11, B19).
- [ ] Bench gates in the budget table pass; S1, S2, S7 do not regress.
- [ ] SVG and mislabeled files cannot run script in the app (edge cases).

## Not verified
- T3 and Zeron paste-to-file threshold numbers (T3 `pastedTextDisposition` body not read).
- T3 desktop window-capture code in `apps/desktop` (not found); only the web settings route and contract types were seen.
- Whether stream-json for Claude Code, Codex `turn/start` and OpenCode `/prompt` in the version Markhor runs accept image blocks. T3 code and a Codex schema suggest yes; no live check was run.
- Whether Markhor's HTTP layer has a body-size cap that would block uploads (no setting found by search).
- OpenCode and pi model image support flags (T3 sends images regardless; Codex alone exposes modalities).
- GitHub search API was rate limited; issues came from `gh issue list --search`, top results only. Zeron `comet` issues were not searched beyond "attachment".
