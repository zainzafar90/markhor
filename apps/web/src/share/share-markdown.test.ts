import assert from "node:assert/strict";
import { test } from "node:test";

import type { MdDocument } from "../markdown/parse/markdown-tree.ts";
import { parseShareReplies } from "./share-markdown.ts";

const DOCUMENT: MdDocument = { blocks: [], omitted: 0, fence: null };

test("HTML preparation parses each distinct reply once and leaves other items alone", async () => {
  const parsed: string[] = [];
  const replies = await parseShareReplies(
    [
      { kind: "reply", text: "one" },
      { kind: "thinking", text: "private" },
      { kind: "reply", text: "one" },
      { kind: "reply", text: "two" },
    ],
    async (text) => {
      parsed.push(text);

      return DOCUMENT;
    },
  );

  assert.deepEqual(parsed, ["one", "two"]);
  assert.deepEqual([...replies.keys()], ["one", "two"]);
});

test("a worker parse failure refuses the export instead of dropping a reply", async () => {
  await assert.rejects(
    parseShareReplies([{ kind: "reply", text: "one" }], async () => {
      throw new Error("worker failed");
    }),
    /worker failed/,
  );
});

test("closing an HTML preview stops scheduling its remaining replies", async () => {
  const controller = new AbortController();
  const parsed: string[] = [];

  await assert.rejects(
    parseShareReplies(
      [
        { kind: "reply", text: "one" },
        { kind: "reply", text: "two" },
      ],
      async (text) => {
        parsed.push(text);
        controller.abort();

        return DOCUMENT;
      },
      controller.signal,
    ),
    { name: "AbortError" },
  );
  assert.deepEqual(parsed, ["one"]);
});
