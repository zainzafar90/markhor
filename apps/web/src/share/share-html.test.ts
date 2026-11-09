import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShareItem } from "../contract/transfer/share-contract.ts";
import { parseMarkdown } from "../markdown/parse/markdown-parse.ts";
import { renderShareHtml, type ShareTheme } from "./share-html.ts";

const THEME: ShareTheme = {
  bg: "#0c0c0d",
  raised: "#151517",
  subtle: "#1c1c1f",
  border: "#35353b",
  text: "#ededef",
  muted: "#a4a4ab",
  accent: "#6cb0ff",
  warn: "#f0b450",
  code: "#111113",
};

const HOSTILE = [
  "<script>alert(1)</script>",
  '<img src="https://evil.example/p.png" onerror="alert(1)">',
  "![tracker](https://evil.example/t.png)",
  "[run](javascript:alert(1))",
  "[ok](https://example.com/a?b=1&c=2)",
  "```html\n</code></pre><script>alert(2)</script>\n```",
  "<iframe src=//evil.example></iframe>",
].join("\n\n");

function page(items: readonly ShareItem[], title = "A chat"): string {
  const replies = new Map(
    items
      .filter((item) => item.kind === "reply")
      .map((item) => [item.text, parseMarkdown(item.text, false)]),
  );

  return renderShareHtml({ title, items, theme: THEME }, replies, new Map());
}

function reply(text: string): ShareItem {
  return { kind: "reply", text };
}

function user(text: string): ShareItem {
  return { kind: "user", time: "2026-10-26 09:14", text, starred: false, attachments: [] };
}

test("HTML export reuses prepared Markdown trees instead of parsing replies again", () => {
  const replies = new Map([["source", parseMarkdown("**prepared**", false)]]);
  const html = renderShareHtml(
    { title: "Chat", items: [reply("source")], theme: THEME },
    replies,
    new Map(),
  );

  assert.match(html, /<strong>prepared<\/strong>/);
  assert.throws(() =>
    renderShareHtml(
      { title: "Chat", items: [reply("source")], theme: THEME },
      new Map(),
      new Map(),
    ),
  );
});

test("a hostile reply cannot add a script, a frame, an image or an event handler", () => {
  const html = page([reply(HOSTILE)]);
  const tags = html.match(/<[^>]+>/g) ?? [];

  assert.doesNotMatch(html, /<script|<iframe|<img|<link|<object|<embed|<form/i);
  assert.equal(
    tags.filter((tag) => /\son\w+\s*=/i.test(tag)).length,
    0,
    "no tag carries an event handler",
  );
  assert.equal(tags.filter((tag) => /\ssrc\s*=/i.test(tag)).length, 0, "nothing loads by src");
  assert.doesNotMatch(html, /javascript:/i);
});

test("the page names no remote load and tells the browser to refuse every one", () => {
  const html = page([reply("![x](https://evil.example/t.png)"), user("hi")]);

  assert.match(
    html,
    /<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">/,
  );
  assert.doesNotMatch(html, /url\(|@import|<link|\ssrc=/i);
  assert.match(html, /Image: tracker|Image: x/);
});

test("an https link stays a link that opens nothing on its own", () => {
  const html = page([reply("[ok](https://example.com/a?b=1&c=2)")]);

  assert.match(
    html,
    /<a href="https:\/\/example\.com\/a\?b=1&amp;c=2" rel="noopener noreferrer">ok<\/a>/,
  );
});

test("a code block keeps markup as text", () => {
  const html = page([reply("```html\n</code></pre><script>alert(2)</script>\n```")]);

  assert.match(html, /&lt;\/code&gt;&lt;\/pre&gt;&lt;script&gt;/);
});

test("the title and a user message are escaped and keep their line breaks", () => {
  const html = page([user("a <b>bold</b>\nsecond line")], "T <i>&</i>");

  assert.match(html, /<title>T &lt;i&gt;&amp;&lt;\/i&gt;<\/title>/);
  assert.match(html, /a &lt;b&gt;bold&lt;\/b&gt;\nsecond line/);
});

test("a redacted value is marked so a reader can see where it was", () => {
  const html = page([reply("the key is [redacted] now"), user("token [redacted]")]);

  assert.equal(html.match(/<mark class="hidden">\[redacted\]<\/mark>/g)?.length, 2);
});

test("a tool line, its output, thinking and a notice each have their own element", () => {
  const html = page([
    { kind: "agent", agent: "Codex", model: "gpt-6" },
    { kind: "tool", line: "Ran `cargo test` · exit 1", output: "FAILED <x>" },
    { kind: "thinking", text: "hmm" },
    { kind: "notice", text: "Forked from Q" },
  ]);

  assert.match(html, /Codex · gpt-6/);
  assert.match(html, /<p class="tool">Ran <code>cargo test<\/code> · exit 1<\/p>/);
  assert.match(html, /<pre class="output">FAILED &lt;x&gt;<\/pre>/);
  assert.match(html, /<details class="thinking"><summary>Thinking<\/summary>/);
  assert.match(html, /<p class="notice">Forked from Q<\/p>/);
});

test("the same items and theme give the same bytes", () => {
  const items = [user("a"), reply("**b**")];

  assert.equal(page(items), page([...items]));
});

test("the theme colours reach the style and nothing else is read from the page", () => {
  const html = page([reply("x")]);

  assert.match(html, /--bg: #0c0c0d/);
  assert.match(html, /--text: #ededef/);
  assert.doesNotMatch(html, /light-dark\(/);
});

test("a reply too long for the renderer says what it left out", () => {
  const html = page([reply(`${"word ".repeat(50_000)}`)]);

  assert.match(html, /characters of this reply were left out/);
});
