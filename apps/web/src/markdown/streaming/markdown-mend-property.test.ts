import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { codeText, type MdBlock, type MdInline } from "../parse/markdown-tree.ts";

const SAMPLES = [
  "## Plan\nThe **durable** queue runs *each* `step`. See [spec](https://x.dev/s?id=1) and ~~old~~.",
  "[docs](https://x \"title [literal\") then *em* and [b](c 't *x') and [d](e (f [g)) end",
  "- [x] parse **stream**\n- [ ] replay `journal`\n  ~~~\n  > ~~ keep\n  ~~~\n- after __strong__",
  "> quote *a*\n> ```\n> code **x\n> ```\n> after [l](u)",
  "~~~\nkeep\n> ~~\n~~~~\n\n```\n```\nafter\n\n````md\n```inner\n```\n````",
  "| a | b |\n|---|--:|\n| `c` | **d** |\n\nSetext\n------\n\n1. one\n2. two [x](https://x/a_(b))",
];

function inlineText(nodes: readonly MdInline[]): string {
  return nodes
    .map((node) => {
      if (node.kind === "text" || node.kind === "inline_code") {
        return node.text;
      }

      if (node.kind === "image") {
        return node.alt;
      }

      return "children" in node ? inlineText(node.children) : "";
    })
    .join("");
}

function blockText(block: MdBlock): string {
  switch (block.kind) {
    case "paragraph":
    case "heading": {
      return inlineText(block.children);
    }
    case "code": {
      return codeText(block.lines);
    }
    case "table": {
      return [block.head, ...block.rows].flat().map(inlineText).join("");
    }
    case "list": {
      return block.items.map((item) => item.children.map(blockText).join("")).join("");
    }
    case "blockquote":
    case "callout":
    case "details": {
      return block.children.map(blockText).join("");
    }
    case "footnotes": {
      return block.items.flatMap((item) => item.children.map(blockText)).join("");
    }
    case "diagram": {
      return block.source;
    }
    case "math": {
      return block.tex;
    }
    case "thematic_break": {
      return "";
    }
  }
}

function rendered(source: string, streaming: boolean): string {
  const text = parseMarkdown(source, streaming).blocks.map(blockText).join("");

  return text.replace(/[\s​]/g, "");
}

function isSubsequence(part: string, whole: string): boolean {
  let at = 0;

  for (const char of whole) {
    at += char === part.charAt(at) ? 1 : 0;
  }

  return at === part.length;
}

/* mend keeps "text\n-" a paragraph on purpose */
const SETEXT_TYPING = /\n {0,3}(?:-{1,2}|={1,2})$/;

/* closers are consumed, so only text may disappear */
test("a mended prefix never shows text its full parse lacks", () => {
  for (const sample of SAMPLES) {
    for (let at = 1; at <= sample.length; at += 1) {
      const prefix = sample.slice(0, at);

      if (SETEXT_TYPING.test(prefix)) {
        continue;
      }

      const mended = rendered(prefix, true);
      const full = rendered(prefix, false);

      assert.ok(isSubsequence(mended, full), `${JSON.stringify(prefix)}: ${mended} vs ${full}`);
    }
  }
});
