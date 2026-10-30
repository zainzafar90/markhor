**NO-GO for deployment.**

- **P1 — SVG previews can become scripted documents.** [file-image-blob.ts:13](apps/web/src/files/file-image-blob.ts:13), [file-viewer-image.tsx:22](apps/web/src/files/file-viewer-image.tsx:22). Raw SVG becomes a same-origin blob. Browser “Open image in new tab” can navigate it as a document, enabling script access to the stored bearer token. This follows [SVG context rules](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/SVG_as_an_image) and [blob navigation rules](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob); browser reproduction remains unrun. **Fix:** rasterize SVG or serve it through an isolated, sandboxed response.

- **P1 — Registered reference roots can escape permanently.** [folder-file-root.rs:24](crates/server/src/files/folder-file-root.rs:24). After registration, replace the reference directory or an ancestor with an outside symlink. Exact `root_id` matching still passes; list/read/image follow the replacement, and reads trust its canonical destination as their root. **Fix:** reject canonical-root changes and pin the verified directory before filesystem operations.

- **P1 — Check/open races bypass containment and regular-file checks.** [folder-file-read.rs:60](crates/server/src/files/folder-file-read.rs:60), [folder-file-image.rs:46](crates/server/src/files/folder-file-image.rs:46). A process able to mutate the tree can replace a checked component before `File::open`, exposing outside-root content or substituting a FIFO that blocks a worker. The new image endpoint inherits the existing text-read race. **Fix:** use descriptor-relative containment, nonblocking opens, and `fstat` on the descriptor actually read.

- **P2 — Untrusted Markdown inherits automatic network requests.** [file-viewer-markdown.tsx:37](apps/web/src/files/file-viewer-markdown.tsx:37), [rich-diagram-frame.ts:67](apps/web/src/markdown/rich-diagram-frame.ts:67). Opening a README containing Mermaid image nodes reaches the unfixed renderer without network-blocking CSP. [Mermaid loads those URLs during rendering](https://raw.githubusercontent.com/mermaid-js/mermaid/mermaid@12.2.0/packages/mermaid/src/rendering-util/rendering-elements/shapes/imageSquare.ts), bypassing image consent and exposing device network information. **Fix:** block network access in the rendering frame except the exact engine asset.

- **P2 — The file cap does not bound tree size.** [file-tree-build.ts:32](apps/web/src/file-tree/file-tree-build.ts:32). Twenty-five thousand paths with distinct top-level directories and 77 nested one-character folders occupy **4,175,000 bytes**, yet create **1,950,000 directory nodes**. Construction and sorting run synchronously; virtualisation only limits mounted rows. **Fix:** bound total nodes/directory prefixes, report truncation, and chunk construction. The committed benchmark misses this shape.

- **P2 — Markdown links open the wrong file/root.** [file-viewer-markdown.tsx:24](apps/web/src/files/file-viewer-markdown.tsx:24). `docs/README.md` linking to `guide.md` resolves against the scoped index, then inherits callbacks that open chat-root `guide.md`. Reference previews also lose `root_id`. **Fix:** carry normalized root-relative paths and the selected root through viewer/editor callbacks.

- **P2 — Parent-relative Markdown images fail.** [file-viewer-kind.ts:37](apps/web/src/files/file-viewer-kind.ts:37). `docs/README.md` containing `![image](../assets/x.png)` fails membership checking before resolution. This breaks B7. **Fix:** normalize against the Markdown directory, then check containment and membership in the complete selected-root index.

- **P2 — Markdown position links regress.** [file-viewer-content.tsx:43](apps/web/src/files/file-viewer-content.tsx:43). Opening `README.md:200` defaults to rendered Markdown, discarding line/range highlighting and scrolling while still displaying “Line 200”. **Fix:** open positioned targets in source mode or map positions into rendered blocks.

- **P2 — Rendered Markdown silently hides truncation.** [file-viewer-markdown.tsx:39](apps/web/src/files/file-viewer-markdown.tsx:39). Files exceeding 1 MiB bypass `FileBody`’s truncation warning; the omitted file tail is unexplained. **Fix:** display the server truncation flag and byte-cap notice in both modes.

- **P2 — Transcript-dialog files remain stale after turns.** [use-file-tree-changed.ts:43](apps/web/src/file-tree/use-file-tree-changed.ts:43). Read invalidation exists only for the Files pane’s `openPath`. A transcript-opened dialog keeps old content after the agent changes that file, violating B8. **Fix:** share changed-file invalidation with every open viewer.

- **P3 — Symlinks lack the required link marker.** [file-tree-build.ts:87](apps/web/src/file-tree/file-tree-build.ts:87). Every listed entry becomes an ordinary file, so users cannot identify links as B3 requires. **Fix:** have the integrator add symlink metadata to the listing contract and render its marker.

**Confidence: 92%** — verified call chains and tree-size arithmetic. No tests, builds, or browser reproduction ran; checkout unchanged.

