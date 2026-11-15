# Artifacts chip and list

A small chip above the composer, "Artifacts · 5", opens a list of the files the agent put in front of you in this
chat, in two groups: **Shown** and **Changed**. Claude's iOS app has the same chip
(`docs/design-refs/chat-claude-ios-glass-chrome.jpg`). Web and the native iOS app. No server or contract change:
everything comes from blocks and the chat diff, which the phone and the web already read.

## What counts

- Every file from a `show_file` card, images and other files. The card already decides what is valid: an unreadable,
  failed or cut result is not a card, so it is not an artifact.
- **Shown:** every file from a `show_file` card (above).
- **Changed:** every file the chat diff lists as added, modified or renamed. A deleted file is not listed.
- Left out on purpose: images the agent only read (kept tool-result images) and the user's own attachments. They
  are in the image gallery already.

### Source of the Changed group

The chat already knows its changed files two ways. The choice:

- **Chosen: the chat diff** (`GET .../diff`, the "N files +84 -21" chip and the Changes panel: working tree against
  the base branch). It sees shell writes too (`sed -i`, a build step, `git mv`), carries a status and counts per
  file, and both clients already read it (web: `diffQuery`, cached and shared with the changes chip; phone:
  `chat_diff`, now also `chat_changed_files`, which keeps only path, status and counts). Nothing new on the server.
- **Fallback and attribution: edit and write tool steps** (`facts.paths` or `facts.target` of an `edit` step). They
  tie a file to the turn and the transcript row that touched it (for order and "Jump to message") but alone they
  carry no size or kind, miss shell writes and name absolute paths that may be outside the folder. A step path
  matches a diff path when equal or when it ends with `/` and the diff path; a step with no diff file lists
  nothing, so a path outside the folder is ignored.
- A per-turn checkpoint diff (`turn_diff`) would be exact to the agent's own edits, but needs one read per turn or a
  new call on the phone. Not used.

Limits of the chat diff:

- It is against the base branch, so edits made before this chat, or by another chat on the same branch, are listed
  as well. Committed work still counts (the diff is branch against base).
- It carries no time, so a file with no matching edit step has no turn and sorts after the touched ones, in diff
  order. It has no "Jump to message".
- A chat with no project folder has no diff: no Changed group.
- The diff is capped by the server (500 files, `truncated`). The list shows at most 200 changed files; the rest are
  counted in a line "N more changed files in Changes". The chip counts only the files listed.
- Paths are relative to the repo root. A chat folder below the root would not match a shown path; the file then
  appears in both groups.
- The phone reads the diff when the chat opens, when a run ends, when an edit step appears and when the sheet
  opens. Web reads it through the shared cache that workspace events already refresh. No new timer, process or table.

## The list

One pure function per platform, same rules, same test cases: `artifact_entries` in `crates/mobile-core` and
`artifactsOf` in TypeScript.

- **Order:** each group newest first. A card's files keep the card's own order. There is no per-block clock in the blocks, so
  "newest" is the card's place in the transcript.
- **De-duplication:** by path. A path shown again counts once, with the latest card's caption, size, kind and
  position. The same path twice in one card counts once.
- **Each entry:** file name, folder (the path without the name; empty at the chat folder's root), kind (image or
  file), size, caption if any, the opening line of the user message that began the turn ("From"; none if that
  message is not loaded), and the id of the card that showed it.
- **Turn:** the nearest earlier user message, first non-empty line, cut at 60 characters. The chat loads in pages,
  so a turn number would be wrong when older pages are not loaded; the words stay right.
- A rewound card is not counted.
- **Changed group:** files not already shown, touched ones newest first by their last edit step, then the rest in
  diff order. A file in both groups appears once, under Shown, with a small "edited" mark.
- **Each Changed entry:** file name, folder, created (diff status added) or edited (modified or renamed, new
  path), added and removed counts (none for binary or oversized files), and when an edit step names it: the id of
  the row that touched it and the opening line of its turn.
- The count on the chip is the number of distinct files across both groups. Shown files cover the loaded part of the
  chat, as the image gallery does.
- Pure function and test vectors: `artifactListOf` (`apps/web/src/agent-show/artifacts/artifacts-changed-list.ts`)
  and `artifact_list` (`crates/mobile-core/src/artifacts/artifacts-changed.rs`): de-duplication across groups,
  order, counts, cap, created and edited, deleted, a path outside the folder.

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
- **Tap a Changed row:** web opens the diff panel on All changes, scrolled to that file and expanded. The phone opens
  the Changes sheet with that file's patch screen pushed (Back returns to the list). A changed `.html` file is
  never playable from here; playing stays tied to shown pages.
- **Changed row:** kind icon, name, folder (muted), "+84 -21" in the diff colours or "new" for a created file.
  "Jump to message" shows only when an edit step ties the row to a turn.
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

- A per-turn changed-files summary from the server (exact attribution, a time per file).
- Artifacts from other chats, or a project-wide list.
- Copying files so they survive deletion.
- Android.
