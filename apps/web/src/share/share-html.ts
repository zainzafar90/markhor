import type { ShareItem } from "../contract/share-contract.ts";
import { parseMarkdown } from "../markdown/markdown-parse.ts";
import { untrustedBlocks } from "../markdown/markdown-untrusted.ts";
import { escapeHtml, escapeText } from "./share-html-escape.ts";
import { blocksHtml } from "./share-html-markdown.ts";
import { shareStyle, type ShareTheme } from "./share-html-style.ts";

export type { ShareTheme } from "./share-html-style.ts";

/* no script, no frame, no load of any kind */
const POLICY = "default-src 'none'; style-src 'unsafe-inline'";

/* a reply is other people's text: parsed, then stripped of loads */
function replyHtml(text: string): string {
  const document = parseMarkdown(text, false);
  const body = blocksHtml(untrustedBlocks(document.blocks));

  if (document.omitted === 0) {
    return body;
  }

  const note = `${document.omitted} characters of this reply were left out`;

  return `${body}\n<p class="notice">${escapeHtml(note)}</p>`;
}

/* the backtick pairs of a tool line are its code */
function toolLineHtml(line: string): string {
  return line
    .split("`")
    .map((part, at) => (at % 2 === 1 ? `<code>${escapeText(part)}</code>` : escapeText(part)))
    .join("");
}

function userHtml(item: Extract<ShareItem, { kind: "user" }>): string {
  const when = item.time === null ? "" : ` · ${escapeHtml(item.time)}`;
  const star = item.starred ? " ★" : "";
  const images =
    item.attachments.length === 0
      ? ""
      : `\n<p class="attached">Images: ${escapeText(item.attachments.join(", "))}</p>`;

  return `<h2>You${when}${star}</h2>\n<div class="user">${escapeText(item.text)}</div>${images}`;
}

function itemHtml(item: ShareItem): string {
  switch (item.kind) {
    case "user": {
      return userHtml(item);
    }
    case "agent": {
      return `<p class="agent">${escapeText(`${item.agent} · ${item.model}`)}</p>`;
    }
    case "reply": {
      return replyHtml(item.text);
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

/* deterministic: the same items and theme give the same bytes */
export function renderShareHtml(input: {
  title: string;
  items: readonly ShareItem[];
  theme: ShareTheme;
}): string {
  const title = escapeHtml(input.title);

  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="${POLICY}">
<title>${title}</title>
<style>
${shareStyle(input.theme)}</style>
</head>
<body>
<main>
<h1>${title}</h1>
${input.items.map(itemHtml).join("\n")}
</main>
</body>
</html>
`;
}
