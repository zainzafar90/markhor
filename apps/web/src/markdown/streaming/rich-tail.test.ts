import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";

test("streamed text joins the open callout's last paragraph, so the callout keeps growing", () => {
  const doc = parseMarkdown("> [!TIP]\n> Use the", true);
  const joined = withTail(doc, " cache", "> [!TIP]\n> Use the");
  const callout = joined[0];

  assert.ok(callout?.kind === "callout");
  assert.deepEqual(callout.children[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "Use the" },
      { kind: "text", text: " cache" },
    ],
  });
});

test("text after a drawn diagram becomes its own paragraph, so the diagram never re-draws", () => {
  const source = "```mermaid\nA-->B\n```";
  const doc = parseMarkdown(source, true);
  const joined = withTail(doc, "\n\nDone", source);

  assert.equal(joined[0], doc.blocks[0]);
  assert.equal(joined[1]?.kind, "paragraph");
});

test("text after a math block becomes its own paragraph", () => {
  const source = "$$\nx\n$$";
  const doc = parseMarkdown(source, true);
  const joined = withTail(doc, "\n\nso", source);

  assert.equal(joined[0], doc.blocks[0]);
  assert.equal(joined[1]?.kind, "paragraph");
});

test("a diagram fence still typing keeps taking code text from the tail", () => {
  const doc = parseMarkdown("```mermaid\nA-->B", true);
  const joined = withTail(doc, "\nB-->C", "```mermaid\nA-->B");

  assert.equal(joined[0]?.kind, "code");
});
