import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { withTail } from "./markdown-tail.ts";
import { codeText, type MdBlock, type MdInline } from "../parse/markdown-tree.ts";

const REPLY = [
  "## Plan",
  "The **durable** queue flushes each *pending* block before `snapshot_page` runs. See " +
    "[the spec](https://example.com/spec?id=1), ![chart](https://x.dev/c.png) and ~~old~~ notes.",
  "- [x] parse the **stream**\n- [ ] replay `journal`\n- plain __strong__ item",
  "1. first\n2. second with [link](https://x.dev/a_(b))",
  "| Step | Owner | Latency |\n|---|---|---:|\n| flush queue | `worker` | 12 ms |\n| replay | **adapter** | 7 ms |",
  "```ts\nexport function ready(items: readonly string[]): boolean {\n  return items.every((item) => item.length > 0);\n}\n```",
  "````md\n```inner\n```\n````",
  "> A quote with *emphasis* and `code`.",
  "- item\n  ~~~\n  [doc](broken **x\n  ~~~\n  Warning: keep **this**.",
  "Setext title\n------------",
  "Done, ***really*** done; snake_case and 2*3 stay.",
].join("\n\n");

/* rows: one per block, code and table lines */
function rows(blocks: readonly MdBlock[]): number {
  return blocks.reduce((sum, block) => {
    switch (block.kind) {
      case "code": {
        return sum + block.lines.length;
      }
      case "table": {
        return sum + 1 + block.rows.length;
      }
      case "list": {
        return (
          sum + block.items.reduce((total, item) => total + Math.max(1, rows(item.children)), 0)
        );
      }
      case "blockquote": {
        return sum + Math.max(1, rows(block.children));
      }
      default: {
        return sum + 1;
      }
    }
  }, 0);
}

function inlineText(nodes: readonly MdInline[]): string {
  return nodes
    .map((node) => {
      if (node.kind === "text" || node.kind === "inline_code") {
        return node.text;
      }

      if (node.kind === "image") {
        return `Image: ${node.alt}`;
      }

      return "children" in node ? inlineText(node.children) : "";
    })
    .join("");
}

/* shown characters; a task box counts as three */
function shown(blocks: readonly MdBlock[]): number {
  const text = blocks
    .map((block): string => {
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
          const boxes = block.items.filter((item) => item.task !== "none").length;
          const markers = block.items.map((_, index) =>
            block.ordered ? `${(block.start ?? 1) + index}.` : "-",
          );
          const body = shown(block.items.flatMap((item) => item.children));

          return markers.join("") + "box".repeat(boxes) + "x".repeat(body);
        }
        case "blockquote":
        case "callout":
        case "details": {
          return "x".repeat(shown(block.children));
        }
        case "footnotes": {
          return "x".repeat(shown(block.items.flatMap((item) => item.children)));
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
    })
    .join("");

  return text.replace(/[\s|\u200B]/g, "").length;
}

type Frame = { rows: number; shown: number; at: number };

function assertSteady(frames: readonly Frame[], label: string): void {
  frames.slice(1).forEach((frame, index) => {
    const before = frames[index];

    if (!before) {
      return;
    }

    const context = `${label} at ${frame.at}: ${JSON.stringify(REPLY.slice(0, frame.at).slice(-40))}`;

    assert.ok(frame.rows >= before.rows, `rows ${before.rows} → ${frame.rows} ${context}`);
    assert.ok(frame.shown >= before.shown - 2, `shown ${before.shown} → ${frame.shown} ${context}`);
  });
}

function prefixes(): number[] {
  return Array.from({ length: REPLY.length }, (_, index) => index + 1);
}

test("mending never changes complete Markdown", () => {
  const complete = REPLY.split("\n\n").map((_, index, parts) =>
    parts.slice(0, index + 1).join("\n\n"),
  );

  for (const source of complete) {
    /* a trailing comment block is never mended */
    const unmended = parseMarkdown(`${source}\n\n<!-- end -->`, true).blocks.slice(0, -1);

    assert.deepEqual(parseMarkdown(source, true).blocks, unmended, source.slice(-40));
  }
});

test("parsing every prefix never shrinks the reply", () => {
  const frames = prefixes().map((at) => {
    const { blocks } = parseMarkdown(REPLY.slice(0, at), true);

    return { rows: rows(blocks), shown: shown(blocks), at };
  });

  assertSteady(frames, "parse");
});

test("the unparsed tail between parses never shrinks the reply", () => {
  for (const every of [2, 3, 5, 7, 11, 16, 23, 41, 64]) {
    let parsed = 0;
    let doc = parseMarkdown("", true);

    const frames = prefixes().map((at) => {
      if (at - parsed >= every) {
        parsed = at;
        doc = parseMarkdown(REPLY.slice(0, at), true);
      }

      const text = REPLY.slice(0, at);
      const view = withTail(doc, text.slice(parsed), text.slice(0, parsed));

      return { rows: rows(view), shown: shown(view), at };
    });

    assertSteady(frames, `tail every ${every}`);
  }
});
