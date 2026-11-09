import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShareItem } from "../../contract/transfer/share-contract.ts";
import { renderShareHtml, type ShareTheme } from "../share-html.ts";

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

function user(...attachments: string[]): ShareItem {
  return { kind: "user", time: null, text: "look", starred: false, attachments };
}

function page(items: readonly ShareItem[], images: ReadonlyMap<number, string>): string {
  return renderShareHtml({ title: "A chat", items, theme: THEME }, new Map(), images);
}

test("a loaded image shows inline and a missing one stays a name", () => {
  const html = page([user("a.png", "<b>.png")], new Map([[0, "data:image/png;base64,YWJj"]]));

  assert.match(html, /<img src="data:image\/png;base64,YWJj" alt="a\.png">/);
  assert.match(html, /Image: &lt;b&gt;\.png/);
  assert.doesNotMatch(html, /<b>/);
});

test("indexes continue across turns in export order", () => {
  const html = page([user("a.png"), user("b.png")], new Map([[1, "data:image/gif;base64,YWJj"]]));

  assert.match(html, /Image: a\.png/);
  assert.match(html, /<img src="data:image\/gif;base64,YWJj" alt="b\.png">/);
});

test("only a page with images may load data images, and nothing else", () => {
  const withImage = page([user("a.png")], new Map([[0, "data:image/png;base64,YWJj"]]));
  const without = page([user("a.png")], new Map());

  assert.match(withImage, /content="default-src 'none'; style-src 'unsafe-inline'; img-src data:"/);
  assert.doesNotMatch(without, /img-src/);
});
