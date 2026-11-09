import type { ShareItem } from "../contract/transfer/share-contract.ts";
import type { MdDocument } from "../markdown/parse/markdown-tree.ts";
import { untrustedBlocks } from "../markdown/parse/markdown-untrusted.ts";
import { escapeHtml, escapeText } from "./share-html-escape.ts";
import { blocksHtml } from "./share-html-markdown.ts";
import type { ShareImages } from "./image/share-images.ts";
import { shareStyle, type ShareTheme } from "./share-html-style.ts";

export type { ShareTheme } from "./share-html-style.ts";

/* inert: no script, frame or load */
const POLICY = "default-src 'none'; style-src 'unsafe-inline'";
const POLICY_WITH_IMAGES = `${POLICY}; img-src data:`;

/* replies are untrusted: loads are stripped */
function replyHtml(text: string, replies: ReadonlyMap<string, MdDocument>): string {
  const document = replies.get(text);

  if (document === undefined) {
    throw new Error("The reply has not been prepared.");
  }

  const body = blocksHtml(untrustedBlocks(document.blocks));

  if (document.omitted === 0) {
    return body;
  }

  const note = `${document.omitted} characters of this reply were left out`;

  return `${body}\n<p class="notice">${escapeHtml(note)}</p>`;
}

function toolLineHtml(line: string): string {
  return line
    .split("`")
    .map((part, at) => (at % 2 === 1 ? `<code>${escapeText(part)}</code>` : escapeText(part)))
    .join("");
}

function imageHtml(name: string, uri: string | undefined): string {
  return uri === undefined
    ? `<p class="attached">Image: ${escapeText(name)}</p>`
    : `<figure><img src="${uri}" alt="${escapeHtml(name)}"><figcaption class="attached">${escapeText(name)}</figcaption></figure>`;
}

function userHtml(
  item: Extract<ShareItem, { kind: "user" }>,
  first: number,
  images: ShareImages,
): string {
  const when = item.time === null ? "" : ` · ${escapeHtml(item.time)}`;
  const star = item.starred ? " ★" : "";
  const shown = item.attachments.map((name, at) => imageHtml(name, images.get(first + at)));
  const attached = shown.length === 0 ? "" : `\n${shown.join("\n")}`;

  return `<h2>You${when}${star}</h2>\n<div class="user">${escapeText(item.text)}</div>${attached}`;
}

function itemHtml(
  item: ShareItem,
  replies: ReadonlyMap<string, MdDocument>,
  first: number,
  images: ShareImages,
): string {
  switch (item.kind) {
    case "user": {
      return userHtml(item, first, images);
    }
    case "agent": {
      return `<p class="agent">${escapeText(`${item.agent} · ${item.model}`)}</p>`;
    }
    case "reply": {
      return replyHtml(item.text, replies);
    }
    case "tool": {
      const output =
        item.output === null ? "" : `\n<pre class="output">${escapeText(item.output)}</pre>`;

      return `<p class="tool">${toolLineHtml(item.line)}</p>${output}`;
    }
    case "thinking": {
      return `<details class="thinking"><summary>Thinking</summary><div class="user">${escapeText(item.text)}</div></details>`;
    }
    case "notice": {
      return `<p class="notice">${escapeText(item.text)}</p>`;
    }
  }
}

/* deterministic: same input, same bytes */
export function renderShareHtml(
  input: { title: string; items: readonly ShareItem[]; theme: ShareTheme },
  replies: ReadonlyMap<string, MdDocument>,
  images: ShareImages,
): string {
  let first = 0;
  const body = input.items.map((item) => {
    const html = itemHtml(item, replies, first, images);

    first += item.kind === "user" ? item.attachments.length : 0;

    return html;
  });
  const title = escapeHtml(input.title);

  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="${images.size === 0 ? POLICY : POLICY_WITH_IMAGES}">
<title>${title}</title>
<style>
${shareStyle(input.theme)}</style>
</head>
<body>
<main>
<h1>${title}</h1>
${body.join("\n")}
</main>
</body>
</html>
`;
}
