# Fast file and browser panes

Piece 2 of 4 from the 2026-11-07 chat-polish request. Zain: "there's lazy loading on browser or file view and it
takes time I want you to do it properly".

## What happens today (web app, `apps/web/src`)

- File viewer dialog is `React.lazy` with `fallback={null}` (`file-links/file-links-provider.tsx:22,97`,
  `shell/app-dialogs.tsx:17,80`): the first click shows nothing until the chunk arrives.
- Files tab (`file-tree/file-tree-pane.tsx`) and preview pane (`preview/preview-pane.tsx`) are lazy in
  `shell/right-pane.tsx:19,25` with "Loading…" text and `null` fallbacks. `shell/deferred-chunks.ts` prefetches
  the palette, cards and deck at idle, but none of file tree, file viewer, preview or diff pane.
- `files/files-queries.ts` `fileTextQuery` has no `staleTime`; every open refetches. The viewer also loads the
  whole folder listing (`file-viewer-content.tsx:68`). Nothing prefetches a file on hover.
- `files/file-viewer-body.tsx:111-114` highlights synchronously on the main thread (lowlight, up to 100 000
  chars, `markdown/code/markdown-highlight.ts:44`) and renders one `<pre>` with every line: a long main-thread
  task and a huge DOM for big files. Markdown files already parse in a worker.
- Preview: chunk lazy with `null` fallback; open slot then ticket in sequence (`use-preview-view.ts:36-68`); the
  iframe stays `opacity: 0` until `onLoad` or 3 s (`preview-frame.tsx:10,23-27`, `styles/preview.css:210-221`);
  "Opening N…" is visually hidden, so the user sees an empty pane.
- Server `get_file` already reads on a blocking thread (`crates/server/src/http/workspace/file-routes.rs`).

## What T3 does (reference only, `~/explore/t3code`)

Lazy right-panel surfaces (`apps/web/src/components/chat/RightPanelSurfaceContent.tsx:28-35`); file preview
renders through a virtualizer with overscan and primes highlighting in a worker
(`components/files/FilePreviewPanel.tsx:616-650,870-876`); large files paint the first screen at once, then a
worker indexes pages (`components/files/LargeTextViewer.tsx:54-145`).

## What we build

1. **Measure first.** Record, for each flow, where time goes (chunk fetch, API round trip, parse, highlight,
   render, iframe load) on the mock and on a real local server serving this repo. Put the numbers in the report
   before and after.
2. **No blank frames.** Every lazy surface gets a skeleton fallback shaped like its final layout (file viewer:
   header with the path + grey line bars; files tab: tree row bars; preview: address bar + empty page with a
   thin progress bar). No "Loading…" text, no `null` fallback for user-opened surfaces.
3. **Chunks ready before the click.** File viewer, files tab, preview pane and diff pane chunks join the idle
   prefetch in `deferred-chunks.ts`, and also start loading on `pointerenter`/`focus` of the controls that open
   them (pane tab buttons, file links in chat, tree rows).
4. **Files feel instant.** `fileTextQuery` gets a `staleTime` (30 s) and is invalidated by whatever file-change
   signal the app already has (`use-file-tree-changed.ts`; reuse it). Hovering or focusing a file link or tree row
   for 120 ms prefetches the file text (`queryClient.prefetchQuery`). The folder listing is not fetched to open a
   file unless the viewer shows something that needs it (check what uses it; drop or defer it).
5. **No main-thread highlight.** Plain text paints immediately; highlighting runs in a Web Worker (reuse the
   markdown worker plumbing in `workers/` and the existing lowlight subset; no new dependency) and swaps in when
   ready. Results are cached by (path, size, hash-of-text) for the session (LRU, ~50 entries).
6. **Big files stay smooth.** Above 2 000 lines the body renders through `@tanstack/react-virtual` (already a
   dependency) with fixed line height; go-to-line and the hit range still work.
7. **Preview shows progress.** The pane shows its bar and a visible "Opening localhost:5173…" state with a progress
   bar immediately; the iframe becomes visible on its first load event, else after 1.5 s (was 3 s) so a slow page
   shows its own loading. Reuse an already-open slot and its ticket when switching back to a server; request the
   ticket as soon as the slot number is known (no extra round trip in the common case). Keep the pane mounted
   (it already is) so returning to it is instant.

## Budgets (measured, in the builder's report)

- Open a file from chat with chunks prefetched and the file cached: content visible within 1 frame (<16 ms after
  click, no network).
- Cold file (not cached, 50 KB TS file, local server): plain text visible < 50 ms after the response; highlighted
  < 300 ms; no main-thread task over 50 ms during open.
- 1 MB file: no main-thread task over 50 ms; scrolling stays at 60 fps (virtualised).
- Pane switch (files, preview, diff) after first idle: skeleton or content in the first frame, never blank.
- Preview: something visible (bar + progress) in the first frame; the page itself visible no later than 1.5 s
  after the iframe starts loading.

## Non-goals

- A code editor (CodeMirror/Monaco), new highlighters (Shiki), or any new dependency.
- Native desktop webview preview (T3's bridge).

## Anti-goals

- Spinners in the middle of empty panes, layout jumps when content replaces the skeleton, flashes of white in
  dark mode while the iframe loads.
