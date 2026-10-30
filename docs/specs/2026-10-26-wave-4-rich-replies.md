# Wave 4: Rich replies (diagrams, math, images, tables, callouts)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Background: gap 34 "Mermaid diagrams and LaTeX math in replies" in [feature gaps](../research/2026-10-25-feature-gaps-zeron-t3.md).

Depends on: wave 3 [message actions](2026-10-25-wave-3-message-actions.md) (Copy reply copies the Markdown source; unchanged), wave 3 [reply comments](2026-10-25-wave-3-reply-comments.md) (text selection in replies), [file browser](2026-10-26-wave-4-file-browser.md) B6 (the image read). HTML pages the agent writes open in the wave 5 preview browser, not inline here.

## Goal
Agent replies show what the agent meant, not just its Markdown source: a flowchart as a diagram, a formula as math, a screenshot from the repo as an image, a wide table you can scroll and copy. All of it stays as safe and as fast as today's renderer, where agent text can never run code or fetch from the network by itself.

## Behaviours

B1 (Must). A ` ```mermaid ` fence renders as a diagram once the fence closes. While streaming, it shows the source, then swaps to the diagram in place with the height reserved, so nothing jumps. A header has "Diagram / Source" and Copy (copies the source). Tap or click opens it full screen with pinch and wheel zoom.
Source: T3 shows source until the fence closes (`t3code/apps/web/src/components/ChatMarkdown.tsx:1522-1533`; `t3code/apps/web/src/components/chat/MarkdownMermaidCodeBlock.tsx:30,42`) and opens a lightbox (`t3code/apps/web/src/components/chat/MermaidDiagram.tsx:186-220`). Zeron renders only settled rows and keeps the streaming tail as source (`comet/crates/ui/src/transcript.rs:7556-7567`; `comet/docs/markdown-preview.md:47`), with a source/diagram toggle and copy (`comet/crates/ui/src/markdown/render.rs:2402-2440`).

B2 (Must). Diagrams are safe and bounded:
- The diagram is shown as an image, so it cannot run script, follow links or load anything.
- Layout runs off the main thread (or in a sandboxed frame); no main-thread task over 50 ms.
- Limits: 16 KiB of source, 256 lines, 2 MiB of output, 3 s to render. Past any limit, or on a parse error, the fence stays as highlighted source with "Couldn't draw this diagram: <short reason>".
- Only diagrams near the viewport render. Results are cached per source and theme (proposal 32 MiB).

Source: Zeron's limits and global render lock (`comet/crates/ui/src/markdown/mermaid.rs:7-9,78-87`), a 64 MiB / 64-entry cache dropped on theme change (`comet/crates/ui/src/markdown/mermaid_cache.rs:15-16,60-67`), and skipping rows that scrolled away (`:127-137`). T3 runs the renderer on the main thread in a layout effect with no size limit or timeout (`MermaidDiagram.tsx:238-255`), and sanitises the SVG with DOMPurify, forbidding `a`, `image`, `foreignObject`, `style` and `href` (`:159-167`).

B3 (Must). Diagrams follow the theme (light, dark and the 12 themes) and re-render on a theme change. Wide diagrams fit the column and scroll sideways past a minimum scale.
Source: T3 maps diagram colours to app tokens (`t3code/apps/web/src/index.css:1742-1751`). Zeron bakes its palette and drops the cache on theme change (`mermaid_cache.rs:60-67,148`).

B4 (Must). Math: `$$…$$` and `\[…\]` blocks, ` ```math ` fences, and `\(…\)` inline render as math. Single-dollar inline math (`$x$`) is off by default, because replies often say "$5 to $10"; a setting turns it on. Unclosed math stays as source while streaming. A formula that fails to parse shows as code, never an error box. Copying a formula copies its TeX.
Source: Zeron renders math by default and leaves unclosed formulas literal (`comet/crates/ui/src/settings.rs:1335`; `comet/crates/ui/src/markdown/mend.rs:21-29`), falling back to code (`render.rs:826-832`; `comet/crates/ui/src/markdown/math.rs:51-53`). T3 has math off by default and, when on, enables single-dollar math (`t3code/packages/contracts/src/settings.ts:477`; `ChatMarkdown.tsx:1584-1585`), with KaTeX `trust:false, maxExpand:1000` (`t3code/apps/web/src/components/chat/MathTypeset.tsx:17-26`).

B5 (Must). Local images: `![alt](path)` where the path is in the chat's file list shows the image from the chat's machine through the image read (file browser B6). Relative paths resolve against the chat folder. Up to 30 rem tall in the reply; tap opens it full size. Missing or refused paths show "Image not found: path" as plain text.
Source: T3 resolves workspace paths to signed asset URLs and shows a placeholder on failure (`t3code/packages/client-runtime/src/markdownImages.ts:44-85`; `t3code/apps/web/src/components/chat/ChatMarkdownMedia.tsx:26-36,306-466`). Zeron does not draw reply images at all (`comet/crates/ui/src/transcript.rs:6533-6539`). Markhor never fetches an image today, only links it (`apps/web/src/markdown/markdown-inline-view.tsx:15-29`).

B6 (Must). Remote images (`https:`) never load by themselves. They show as a "Load image from example.com" chip; one tap loads that one image. `data:` raster images up to 1 MiB show directly. No other scheme loads. Link previews and favicons are never fetched.
Source: T3 loads http(s) images straight away (`markdownImages.ts:15,58-60`) and fetches every external link's favicon from Google (`t3code/apps/web/src/components/ChatMarkdown.browser.test.tsx:93-111`), which leaks each host. Zeron loads only GitHub-hosted images in PR text and makes the rest click-to-load (`comet/crates/ui/src/pull_request_media.rs:339-400`).

B7 (Should). Tables get a header bar with "Copy as Markdown", "Copy as CSV" and a wrap toggle (shown only when a cell is clipped). They keep today's sideways scroll.
Source: T3 `MarkdownTable` (`t3code/apps/web/src/components/chat/MarkdownTable.tsx:22-40,112-163`). Markhor tables scroll with alignment and no copy (`apps/web/src/markdown/markdown-block-view.tsx:11-36`).

B8 (Should). GitHub callouts (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`) render as coloured callouts with an icon. Footnotes render as superscript links with the notes at the end of the reply.
Source: T3 alerts and footnotes (`t3code/packages/shared/src/markdownGithubAlerts.ts:10-53`; `t3code/apps/web/src/index.css:2022-2048`). Zeron has neither (`comet/crates/markdown/src/parser.rs:142-147`). Markhor prints `[^id]` (`apps/web/src/markdown/markdown-parse.ts:59-61`).

B9 (Should). A small allow-list of HTML tags renders: `<details>`/`<summary>` (closed by default, opened by find), `<kbd>`, `<sub>`, `<sup>`, `<br>`. They become parsed elements, never inserted HTML. Every other tag stays text, as today.
Source: T3 runs raw HTML through `rehype-sanitize` and renders `<details>` as a collapsible (`t3code/packages/shared/src/markdownPipeline.ts:130-192`; `t3code/apps/web/src/components/chat/MarkdownDetails.tsx:14-65`). Zeron turns all HTML into text (`parser.rs:1460-1480`). Markhor does the same (`markdown-parse.ts:32-35`).

B10 (Should). Code blocks: a wrap toggle per block (remembered per device), and a filename title from the fence info (` ```ts title=src/a.ts `), which links through open in editor when the file is listed.
Source: T3 wrap and `title=`/`file=` meta (`t3code/apps/web/src/components/chat/MarkdownCodeBlock.tsx:156,248-266`; `MarkdownCodeBlock.logic.ts:15-24`). Zeron's global "Fit" toggle (`render.rs:233-241`). Markhor already has the label, copy, 400-line fold and Run (`apps/web/src/markdown/markdown-code-view.tsx:12,48-99`).

B11 (Later). Line numbers in code blocks. ` ```html ` and ` ```svg ` "Preview" buttons that open the wave 5 preview browser. Agent screenshots gathered per turn (UX idea 5). Video and audio.

## Agent support
All four agents write plain Markdown, so behaviour is the same. Which math delimiters each agent prefers was not checked, so every common form except single-dollar is on by default. GitHub callout syntax is the only callout form supported.

## Markhor today
- Parse in a worker (`mdast-util-from-markdown`, GFM), JSON tree out, React views in (`apps/web/src/markdown/markdown-parse.ts:135-175`; `markdown-tree.ts:1-48`; `use-parsed-markdown.ts:17-65`). 200,000 characters, depth 16 (`markdown-parse.ts:17-20`).
- A test fails if any file inserts raw HTML (`apps/web/src/markdown/markdown-no-inner-html.test.ts:8-24`). Links allow http, https and mailto only (`markdown-href.ts:1-22`).
- Supported: paragraphs, headings, quotes, lists, rules, GFM tables, read-only task lists, highlighted code in 15 grammars including diff (`markdown-highlight.ts:25-44`).
- Not supported: Mermaid (plain code), math (literal), images (link "Image: alt"), HTML (text), footnotes, callouts.
- Streaming: mended parse and an unparsed tail joined to the last block; a new block kind falls to `default: return null` in the tail joiner and must be handled there (`markdown-tail.ts:54-100`).

## Edge cases
- Phone: diagrams fit the width with tap-to-zoom; math scrolls sideways when wider than the column; images cap at the column width.
- Offline client: cached replies render; local images show "Image unavailable offline".
- Two devices: rendering is per device; nothing new is stored on the server.
- VPS vs Mac: local images come from the machine that runs the chat, never the viewing device.
- Crash or hang in a diagram renderer: that diagram shows source with the reason; other replies are unaffected.
- Large data: a reply with 40 diagrams renders only those near the viewport; scrolling the 50k bench chat keeps S2.
- Find (wave 2): finds text in diagram and math source, and opens `<details>` that hold a hit.
- Reply comments (wave 3): selecting across a diagram quotes its source.
- Agent quirks: a reply that wraps Mermaid in ` ```mmd ` or ` ```flowchart ` is not a diagram (exact `mermaid` only).

## Performance budget (S33)
| What | Target | How measured |
| --- | --- | --- |
| First paint of the app | +0 KiB in the first chunk; diagram and math code load on first use | S33 bundle check, S1 unchanged |
| A 100-node flowchart drawn after its fence closes | p95 ≤ 500 ms; no main-thread task over 50 ms | S33 browser |
| 200 inline formulas in one reply | ≤ 2 ms each, ≤ 400 ms total, off the main thread | S33 |
| Streaming 100 deltas/s into a reply with a diagram above | no re-render of the diagram | S33 render counter |
| Scrolling the 50k bench chat with 50 diagrams | S2 unchanged: FPS ≥ 55, no long tasks | S2 |
| Local image painted, 2 MiB PNG, LAN | p95 ≤ 300 ms | S33 |
| Network requests from rendering 1,000 replies with remote images | 0 | S33 network trace |

## Their bugs to avoid
- T3 fetches favicons for every link from Google (`ChatMarkdown.browser.test.tsx:93-111`) and loads remote images on render (`markdownImages.ts:58-60`). Lesson: B6.
- T3 lays out diagrams on the main thread with no limits (`MermaidDiagram.tsx:238-255`). Lesson: B2.
- T3 inserts KaTeX and highlighter output as raw HTML (`MathTypeset.tsx:39`; `MarkdownCodeBlock.tsx:321,389`). Lesson: keep the no-raw-HTML test.
- T3 keeps each full-screen diagram's blob URL until the next one (`MermaidDiagram.tsx:200,215-219`). Lesson: free it on close.
- Zeron's one global diagram lock lets one slow diagram hold up all others (`mermaid.rs:7-9`). Lesson: a time limit per diagram.

## Left out on purpose
T3's raw-HTML pipeline, editable task checkboxes, PR and thread chips, citation chips, artifact cards and video. Zeron's Luau "visuals" (`comet/crates/visual/src/lib.rs:1-16`) and its own math engine. Inline HTML or SVG rendering of any kind.

## Hard constraints
- No raw HTML insertion anywhere; the existing test stays and covers new files.
- Agent text never triggers a network request (B6). Local images only through the image read, only for listed paths.
- No contract change; the image read belongs to the file browser lane.
- Files under 200 lines, named `markdown-*` and `rich-*` in `apps/web/src/markdown/`.

## Acceptance checklist
- [ ] A Mermaid fence streams as source, then draws with no jump (B1).
- [ ] A 20 KiB diagram, a parse error and a 4 s render each fall back to source (B2).
- [ ] Diagrams change with the theme (B3).
- [ ] `$$…$$` and `\(…\)` render; "$5 to $10" stays text by default (B4).
- [ ] A repo screenshot path shows the image; an unlisted path doesn't (B5).
- [ ] A remote image loads only after a tap; no favicon is fetched (B6, S33).
- [ ] Tables copy as Markdown and CSV (B7). Callouts, footnotes and `<details>` render (B8, B9).
- [ ] The S33 gates pass; S1 and S2 unchanged.

## Not verified
- Which diagram engine meets B2 (Mermaid.js in a sandboxed frame, a WASM build of Zeron's `mermaid-rs-renderer` 0.3.1, or T3's `pele`); none was measured and `pele` was not readable (no `node_modules`).
- Native MathML quality in WebKit and Chrome for KaTeX-level formulas.
- That an SVG shown as an image cannot load fonts or subresources in every WebKit version.
