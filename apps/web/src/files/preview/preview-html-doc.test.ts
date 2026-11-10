import assert from "node:assert/strict";
import { test } from "node:test";

import { buildHtmlPreview, HTML_PREVIEW_MAX_CHARS } from "./preview-html-doc.ts";

function frame(scripts: boolean, text = "<p>hi</p>") {
  const built = buildHtmlPreview({ text, truncated: false, scripts });

  assert.equal(built.kind, "frame");

  return built as Extract<typeof built, { kind: "frame" }>;
}

test("scripts off: empty sandbox and no script-src", () => {
  const built = frame(false);

  assert.equal(built.sandbox, "");
  assert.ok(!built.srcdoc.includes("script-src"));
});

test("scripts on: only allow-scripts and inline script-src", () => {
  const built = frame(true);

  assert.equal(built.sandbox, "allow-scripts");
  assert.ok(built.srcdoc.includes("script-src 'unsafe-inline'"));
  assert.ok(!built.sandbox.includes("same-origin"));
});

test("policy blocks network and sits before file content", () => {
  const { srcdoc } = frame(false, "<script>x</script>");

  assert.ok(srcdoc.includes("default-src 'none'; img-src data:; style-src 'unsafe-inline'"));
  assert.ok(srcdoc.indexOf("Content-Security-Policy") < srcdoc.indexOf("<script>"));
  assert.ok(srcdoc.startsWith("<!doctype html>"));
});

test("size cap and truncation give a message", () => {
  const big = buildHtmlPreview({
    text: "a".repeat(HTML_PREVIEW_MAX_CHARS + 1),
    truncated: false,
    scripts: false,
  });
  const cut = buildHtmlPreview({ text: "<p>", truncated: true, scripts: false });

  assert.equal(big.kind, "too-large");
  assert.equal(cut.kind, "too-large");
  assert.equal(
    buildHtmlPreview({ text: "a".repeat(HTML_PREVIEW_MAX_CHARS), truncated: false, scripts: false })
      .kind,
    "frame",
  );
});

test("links target a blocked popup, not the frame", () => {
  const { srcdoc } = frame(false, '<base target="_self"><a href="https://x">x</a>');

  assert.ok(srcdoc.indexOf('<base target="_blank">') < srcdoc.indexOf('<base target="_self">'));
});

test("scripts off: links, areas and refresh cannot navigate the frame", () => {
  const text = [
    '<a target="_self" href="https://x">a</a>',
    "<A\n HREF='https://x'>b</A>",
    '<svg><a xlink:href="https://x">c</a></svg>',
    '<map><area href="https://x"></map>',
    '<meta http-equiv="refresh" content="0;url=https://x">',
    "<meta content='0;url=https://x' http-equiv=Refresh>",
    '<a title="x > y" href="https://x">d</a>',
  ].join("");
  const { srcdoc } = frame(false, text);
  const content = srcdoc.slice(srcdoc.indexOf('<base target="_blank">') + 22);

  assert.ok(!/(?<![\w-])href\s*=/i.test(content), content);
  assert.ok(!/http-equiv\s*=\s*["']?refresh/i.test(content), content);
});

test("scripts on: file links are left alone", () => {
  assert.ok(frame(true, '<a href="https://x">x</a>').srcdoc.includes('<a href="https://x">'));
});

test("unterminated tags scan in linear time", () => {
  const text = "<a ".repeat(HTML_PREVIEW_MAX_CHARS / 3);
  const started = performance.now();

  frame(false, text);

  assert.ok(performance.now() - started < 200);
});

test("a tag hidden inside an unterminated quote is still rewritten", () => {
  const { srcdoc } = frame(false, '<a "x <a href=y>');

  assert.ok(!/(?<![\w-])href\s*=/i.test(srcdoc.slice(30)), srcdoc);
});
