import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "./markdown-parse.ts";
import type { MdBlock, MdInline } from "./markdown-tree.ts";
import { untrustedBlocks } from "./markdown-untrusted.ts";

const HOSTILE = [
  "![pixel](https://evil.example/track.png)",
  "",
  "![inline](data:image/png;base64,AAAA)",
  "",
  "![local](src/a.png)",
  "",
  "```mermaid",
  "graph TD",
  '  A["<img src=https://evil.example/m.png>"]',
  "```",
  "",
  "[mail](mailto:a@b.example) [web](https://github.com/o/r) [file](src/a.ts)",
  "",
  "> ![nested](data:image/png;base64,BBBB)",
].join("\n");

function inlinesOf(blocks: readonly MdBlock[]): MdInline[] {
  return blocks.flatMap((block): MdInline[] => {
    if (block.kind === "paragraph" || block.kind === "heading") {
      return flat(block.children);
    }

    return block.kind === "blockquote" ? inlinesOf(block.children) : [];
  });
}

function flat(nodes: readonly MdInline[]): MdInline[] {
  return nodes.flatMap((node) => ("children" in node ? [node, ...flat(node.children)] : [node]));
}

function shown(): MdBlock[] {
  return untrustedBlocks(parseMarkdown(HOSTILE, false).blocks);
}

test("untrusted text keeps no local or inline-data image, so nothing renders from a path by itself", () => {
  const kinds = inlinesOf(shown()).map((node) => node.kind);

  assert.ok(!kinds.includes("local_image"));
  assert.ok(!kinds.includes("data_image"));
});

test("a remote image stays a tap-to-load image, never an automatic one", () => {
  const remote = inlinesOf(shown()).filter((node) => node.kind === "image");

  assert.equal(remote.length, 1);
});

test("an untrusted diagram fence becomes a plain code block, so the diagram engine is never asked", () => {
  const blocks = shown();

  assert.ok(!blocks.some((block) => block.kind === "diagram"));
  assert.ok(blocks.some((block) => block.kind === "code" && block.language === "mermaid"));
});

test("untrusted links keep only http and https; mail and file links become their text", () => {
  const links = inlinesOf(shown()).filter((node) => node.kind === "link");

  assert.deepEqual(
    links.map((node) => node.href),
    ["https://github.com/o/r"],
  );
});
