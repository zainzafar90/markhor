import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "./markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";
import { codeText } from "./markdown-tree.ts";

test("streamed text joins the last paragraph and keeps earlier blocks", () => {
  const { blocks } = parseMarkdown("# Title\n\nHello");
  const joined = withTail(blocks, " world");

  assert.equal(joined[0], blocks[0], "unchanged blocks keep identity");
  assert.deepEqual(joined[1], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "Hello" },
      { kind: "text", text: " world" },
    ],
  });
});

test("streamed text inside an open fence stays in the code block", () => {
  const { blocks } = parseMarkdown("```ts\nconst a = 1;");
  const code = withTail(blocks, "\nconst b")[0];

  assert.ok(code?.kind === "code");
  assert.equal(codeText(code.lines), "const a = 1;\nconst b");
});

test("streamed text goes into the last list item", () => {
  const { blocks } = parseMarkdown("- one\n- tw");
  const list = withTail(blocks, "o")[0];

  assert.ok(list?.kind === "list");
  assert.deepEqual(list.items[1]?.children[0], {
    kind: "paragraph",
    children: [
      { kind: "text", text: "tw" },
      { kind: "text", text: "o" },
    ],
  });
});

test("after a table or heading the tail is its own paragraph", () => {
  const { blocks } = parseMarkdown("## Done");

  assert.deepEqual(withTail(blocks, "next")[1], {
    kind: "paragraph",
    children: [{ kind: "text", text: "next" }],
  });
  assert.deepEqual(withTail(blocks, ""), blocks);
});
