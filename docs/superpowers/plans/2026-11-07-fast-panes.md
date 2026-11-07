# Fast File and Browser Panes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan
> task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Opening a file, the files tab, the diff pane or the in-app browser never shows a blank pane and never
blocks the main thread; cached files open in one frame.

**Architecture:** Prefetch pane chunks at idle and on intent; skeleton fallbacks; cache and prefetch file text
with TanStack Query; highlight in a worker with a session LRU; virtualise long files; show preview progress and
cut its round trips.

**Tech Stack:** React/TypeScript/Vite, TanStack Query, @tanstack/react-virtual, lowlight, Web Workers, vitest.

**Spec:** `docs/superpowers/specs/2026-11-07-fast-panes-design.md`

## Global Constraints

- ENGINEERING.md: files under 200 lines, kebab-case domain names, no `any`, comments only per the rules.
- No new dependencies.
- No "Loading…" text or `null` fallback for user-opened surfaces; skeletons match final layout (no layout jump).
- Dark mode: no white flash in the preview iframe area.
- Web checks: `pnpm --dir apps/web test`, typecheck and lint scripts from package.json.
- Commits: one line, conventional prefix, body "Built by Sonnet 5.5; Opus revision pending." No attribution.

## Review Focus

- File changed on disk while cached: the viewer must show the new text after the change signal, not 30 s later.
- Worker unavailable or throws (old WebKit, CSP): plain text stays, no error state, one console warning.
- Rapid file switching: a late highlight result for file A must never paint over file B.
- Hover prefetch storms: moving the mouse across 50 tree rows must not fire 50 requests (120 ms dwell).
- Preview slot reused after the dev server restarted on a new port: fall back to a fresh open, no dead iframe.

---

### Task 0: Measure (no code change committed)

- [ ] Run the mock (`pnpm --dir apps/web dev --port 5192 --strictPort`, `/?mock=1`) and a real local server
  serving this repo (see README for how to run `crates/server` locally against a folder; no agent prompts needed).
  With the browser tool's performance trace or `performance.now()` marks, record for: open file from a chat
  link (first and second time), open files tab, open preview, switch panes. Write the numbers into the report
  as "before". Keep the marks out of committed code.

### Task 1: Chunks and skeletons

**Files:** `apps/web/src/shell/deferred-chunks.ts`, `shell/right-pane.tsx`, `file-links/file-links-provider.tsx`,
`shell/app-dialogs.tsx`; create `apps/web/src/shell/pane-skeletons.tsx` (file viewer, tree, preview, diff
skeletons) + CSS; create `apps/web/src/shell/pane-chunks.ts` exporting `loadFileViewer()`, `loadFileTree()`,
`loadPreviewPane()`, `loadDiffPane()` (each returns the same promise every call) used by both `React.lazy` and
the prefetchers; intent hooks on the pane tab buttons and file links.

- [ ] Test: `pane-chunks` returns the identical promise on repeated calls; skeleton components render without
  data. Implement, run checks, commit `perf(web): prefetch pane chunks and show skeletons`.

### Task 2: File text cache and intent prefetch

**Files:** `files/files-queries.ts` (`staleTime: 30_000`), the file-change invalidation (reuse
`file-tree/use-file-tree-changed.ts`'s signal), `files/file-viewer-content.tsx` (drop/defer the folder listing if
only used for something secondary; say what it was used for), create `files/use-file-prefetch.ts`
(`useFilePrefetch(): (path, rootId) => { onPointerEnter, onPointerLeave, onFocus }` with a 120 ms dwell) and wire
it into chat file links and tree rows.

- [ ] Tests: dwell under 120 ms does not prefetch; over 120 ms prefetches once; a change signal for the path
  invalidates its query. Implement, run checks, commit `perf(web): cache and prefetch file text`.

### Task 3: Worker highlighting with LRU

**Files:** create `apps/web/src/workers/highlight-worker.ts`, `files/use-highlighted-lines.ts`
(`useHighlightedLines(text, language): { lines: HighlightedLine[] | null }`, null until ready), a small LRU in
`files/highlight-cache.ts` (key = path + size + a cheap hash of text, 50 entries); modify
`files/file-viewer-body.tsx` to paint plain lines first and swap in highlighted ones. Reuse the existing worker
plumbing in `workers/` and the lowlight subset in `markdown/code/markdown-highlight.ts`.

- [ ] Tests: LRU evicts oldest past 50; stale result (different key than current) is dropped; worker failure
  leaves plain lines and warns once. Implement, run checks, commit `perf(web): highlight files in a worker`.

### Task 4: Virtualised long files

**Files:** `files/file-viewer-body.tsx` + a new `files/file-viewer-virtual-lines.tsx` used above 2 000 lines,
fixed line height from CSS, scroll-to-hit via the virtualizer.

- [ ] Tests: line threshold switch; hit range scroll index math (pure function). Implement, run checks, commit
  `perf(web): virtualise long files`.

### Task 5: Preview progress and fewer round trips

**Files:** `preview/preview-frame.tsx` (reveal on first load or after 1500 ms), `styles/preview.css` (dark
background under the iframe, visible opening state), `preview/preview-pane.tsx` (visible "Opening <host>…" with
progress), `preview/use-preview-view.ts` (reuse open slot + ticket; request ticket right after slot open; fall back
to a fresh open on failure).

- [ ] Tests: reveal timer 1500 ms; slot reuse picks the existing slot for the same server; failure path opens a
  fresh slot. Implement, run checks, commit `perf(web): faster in-app browser open`.

### Task 6: Measure again

- [ ] Repeat Task 0's measurements; report "after" numbers against each budget in the spec, and screenshots of
  each skeleton and the preview opening state (dark mode) under /private/tmp/claude-501/fast-panes-shots/.
