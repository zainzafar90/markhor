# Artifacts chip and list

A small chip above the composer, "Artifacts · 5", opens a list of the files the agent put in front of you in this
chat. Claude's iOS app has the same chip (`docs/design-refs/chat-claude-ios-glass-chrome.jpg`). Web and the native
iOS app. No server or contract change: everything comes from blocks the phone and the web already read.

## What counts

- Every file from a `show_file` card, images and other files. The card already decides what is valid: an unreadable,
  failed or cut result is not a card, so it is not an artifact.
- Left out on purpose:
  - Images the agent only read (kept tool-result images) and the user's own attachments. They are in the image
    gallery already.
  - Files the agent created or edited. The blocks hold only a tool step's `target` and `paths`: no size, no kind,
    no way to tell a deliberate deliverable from a lockfile, shell writes are missed, and the path may be outside the
    chat folder, which Markhor will not open. A reliable list needs server work (a per-turn file summary). Deferred
    in `docs/debt.md`.

## The list

One pure function per platform, same rules, same test cases: `artifact_entries` in `crates/mobile-core` and
`artifactsOf` in TypeScript.

- **Order:** newest first. A card's files keep the card's own order. There is no per-block clock in the blocks, so
  "newest" is the card's place in the transcript.
- **De-duplication:** by path. A path shown again counts once, with the latest card's caption, size, kind and
  position. The same path twice in one card counts once.
- **Each entry:** file name, folder (the path without the name; empty at the chat folder's root), kind (image or
  file), size, caption if any, the opening line of the user message that began the turn ("From"; none if that
  message is not loaded), and the id of the card that showed it.
- **Turn:** the nearest earlier user message, first non-empty line, cut at 60 characters. The chat loads in pages,
  so a turn number would be wrong when older pages are not loaded; the words stay right.
- A rewound card is not counted.
- The count on the chip is the list length. It covers the part of the chat that is loaded, as the image gallery does.

## The chip

- Above the composer, leading edge, shown only when the count is at least 1: a small stack icon, "Artifacts · 5".
  Quiet: muted text and the platform's existing chip style (hairline, no fill change, no shadow).
- Label for assistive tech: "Artifacts, 5 items".
- Phone: at least 44 pt tall.
- It never moves the composer's text field: the composer is pinned at the bottom, the chip is part of what grows
  upward, so a count change only changes the label.
- Stacking from the bottom up, at 390 pt: composer, chip, closing box (reply buttons), then the transcript with the
  status line ("Running in background") as its last row. The chip is closest to the composer.

## Opening it

- **Phone:** a sheet with medium and large detents, titled "Artifacts".
- **Web:** the app's background-tasks pattern: a popover on desktop, a modal sheet on a narrow screen.
- **Rows:** a small thumbnail for an image (read only while the row is on screen, through the existing image
  paths and caches), a file icon otherwise, then name, caption or folder, size. A file that is gone shows "not
  available" in place of the size, as the card does.
- **Tap an image:** the existing image gallery or lightbox at that image. **Tap another file:** the existing file
  viewer (web viewer; the phone's Files sheet at that path).
- **Jump to message:** a trailing action scrolls the transcript to the card that showed the file and closes the
  list. Web has it (`store.jumpTo` loads the page around an older card). The phone has no scroll-to-block today, so
  the action is added there as a small scroll to the card's row; if that row is hidden by the tool display setting
  it does nothing.
- No empty or loading state: the chip is hidden at zero.

## Edge cases

- A chat with 40 shown files: the list scrolls; thumbnails load only for visible rows.
- A file larger than the image cap, or an image that fails to load: "not available" on the row, still listed.
- A caption is per card: two files from one card share it.
- The last card is removed by a rewind: the count drops and the chip disappears at zero.
- Chats on older servers with no `show_file` cards: no chip.

## Not in this change

- Files the agent created or edited (needs server work; see above).
- Artifacts from other chats, or a project-wide list.
- Copying files so they survive deletion.
- Android.
