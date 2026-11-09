import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShareExport } from "../contract/transfer/share-contract.ts";
import { parseMarkdown } from "../markdown/parse/markdown-parse.ts";
import { buildShareFile, fileToShare, shareFileName, type HtmlRenderer } from "./share-file.ts";
import { renderShareHtml, type ShareTheme } from "./share-html.ts";

const THEME: ShareTheme = {
  bg: "#000000",
  raised: "#111111",
  subtle: "#222222",
  border: "#333333",
  text: "#ffffff",
  muted: "#aaaaaa",
  accent: "#0088ff",
  warn: "#ffaa00",
  code: "#111111",
};

const html: HtmlRenderer = (input) => {
  const replies = new Map(
    input.items
      .filter((item) => item.kind === "reply")
      .map((item) => [item.text, parseMarkdown(item.text, false)]),
  );

  return renderShareHtml(input, replies, new Map());
};

function exported(body: ShareExport["body"]): ShareExport {
  return {
    environment_id: "01920000-0000-7000-8000-00000000e001",
    title: "Fix the queue",
    body,
    hidden: 2,
    turns: 1,
    shown_turns: 1,
    bytes: 10,
  };
}

test("a Markdown export is the server's text, untouched", () => {
  const built = buildShareFile(
    exported({ kind: "markdown", text: "# Fix\n" }),
    "markdown",
    null,
    null,
  );

  assert.deepEqual(built, {
    kind: "ok",
    file: { name: "fix-the-queue.md", mime: "text/markdown", text: "# Fix\n" },
  });
});

test("an HTML export is built from the items with the pages theme", () => {
  const built = buildShareFile(
    exported({ kind: "items", items: [{ kind: "reply", text: "hi" }] }),
    "html",
    THEME,
    html,
  );

  assert.equal(built.kind, "ok");
  assert.equal(built.kind === "ok" ? built.file.name : "", "fix-the-queue.html");
  assert.match(built.kind === "ok" ? built.file.text : "", /<p>hi<\/p>/);
});

test("an HTML export without a readable theme fails instead of guessing colours", () => {
  const built = buildShareFile(exported({ kind: "items", items: [] }), "html", null, html);

  assert.deepEqual(built, { kind: "failed", reason: "The page's colours could not be read." });
});

test("a reply in the other format than asked fails instead of being converted", () => {
  const markdown = exported({ kind: "markdown", text: "x" });

  assert.equal(buildShareFile(markdown, "html", THEME, html).kind, "failed");
  assert.equal(
    buildShareFile(exported({ kind: "items", items: [] }), "markdown", null, null).kind,
    "failed",
  );
});

test("a file name is a plain slug of the title", () => {
  assert.equal(shareFileName("Fix: the queue / drain?!", "markdown"), "fix-the-queue-drain.md");
  assert.equal(shareFileName("   ", "html"), "chat.html");
  assert.equal(shareFileName("é ü 日本", "html"), "chat.html");
  assert.equal(shareFileName("a".repeat(200), "markdown").length, 63);
});

test("an HTML export before the page builder has loaded says so", () => {
  const built = buildShareFile(exported({ kind: "items", items: [] }), "html", THEME, null);

  assert.deepEqual(built, { kind: "failed", reason: "The page builder has not loaded." });
});

test("only the file the review shows can be shared, and only once it is ready", () => {
  const built = buildShareFile(
    exported({ kind: "markdown", text: "# hi" }),
    "markdown",
    THEME,
    null,
  );

  assert.equal(built.kind === "ok" && fileToShare(built, true) === built.file, true);
  assert.equal(fileToShare(built, false), null);
  assert.equal(fileToShare(null, true), null);
  assert.equal(fileToShare({ kind: "failed", reason: "x" }, true), null);
});
