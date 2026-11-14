# Images an agent looks at stay with the chat

When an agent reads an image that is outside the chat's folder (a screenshot in `/tmp`), the chat shows an empty
thumbnail slot, because Markhor only serves files from inside the folder. Zain hit this on 14 November 2026
(`docs/design-refs/step-rows-markhor-web-before.png`: "Read /tmp/gate-try/features-alternating.png", no preview).

## What others do

- **T3 Code** keeps the images a tool returns with the turn item and serves them from there, at most 8 per result
  (`packages/shared/src/toolOutput.ts`, `packages/client-runtime/src/work-log/itemDetail.ts`).
- **Zeron** copies tool-result images by value into the chat, at most 4 per result, and never opens the model's
  path (`crates/engine/src/sessions.rs`).
- We do the same: keep the bytes the agent already received. No path outside the folder is ever opened.

## Behaviour

- When a tool result carries images, the adapter passes them on with the result. Claude Code sends them as image
  parts of the tool result (base64, with a media type). Codex and OpenCode are covered only if their results carry
  image bytes in a form the adapter already receives; if not, say so in `docs/debt.md`.
- The server keeps up to 4 images per tool result. Each must sniff as PNG, JPEG, GIF or WebP from its bytes and be
  at most 8 MiB decoded; others are dropped without an error.
- They are stored in the existing attachment store on disk, owned by the chat, and removed with it, exactly as
  uploads are. The tool block lists them as attachment references.
- A chat keeps at most 256 MiB of such images. Past that, new ones are not kept and the block has no list.
- Web: a step's thumbnails use the kept images first, through the existing attachment route, and open full size in
  the existing image viewer. With no kept image, the path read is tried as today.
- The kept copy is what the agent saw at that moment, so the thumbnail survives the file being changed or deleted.
- Chats recorded before this change are untouched.

## Edge cases

- An image part that is not valid base64, or whose bytes are not an image: dropped, the result's text is kept.
- The same image returned twice in one chat is stored twice. Simple beats clever here.
- A result with 9 images keeps the first 4.
- Moving a chat to another machine: kept images follow the rules uploads follow; if uploads do not move, neither do
  these, and the thumbnail slot is empty there.
- The phone apps ignore the new list until they are taught to show it; an older phone must still load the chat.

## Budgets

- No new table if the attachment store's schema already fits; otherwise one migration through the chain.
- No extra agent tokens, no timer, no process. Bytes are written once, off the async path.
- Nothing is read from disk for a step until its thumbnail is on screen.

## Not in this change

- `show_file` for files outside the folder (it could reuse this store later).
- Thumbnails in the native apps.
