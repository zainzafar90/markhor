import assert from "node:assert/strict";
import { test } from "node:test";

import { foldComments, HEADER } from "./reply-comment-format.ts";
import { parseComments } from "./reply-comment-parse.ts";

test("a block sent before labels moved into the quote still shows its file and line", () => {
  const text = `Please look.\n\n${HEADER}\n1. src/a.ts:12-14\n   > const a = 1;\n   rename this`;

  assert.deepEqual(parseComments(text), {
    body: "Please look.",
    items: [
      {
        id: "0",
        quote: "const a = 1;",
        comment: "rename this",
        source: { path: "src/a.ts", from: 12, to: 14 },
      },
    ],
  });
});

test("reply text that looks like a source label stays a plain quote", () => {
  const quote = 'file "x":12\nmore';
  const folded = foldComments("Look.", [{ id: "0", quote, comment: "why", source: null }]);

  assert.deepEqual(parseComments(folded)?.items, [
    { id: "0", quote, comment: "why", source: null },
  ]);
});
