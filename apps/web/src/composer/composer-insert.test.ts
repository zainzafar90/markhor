import assert from "node:assert/strict";
import { test } from "node:test";

import { insertIntoComposer, registerInserter, withSnippet } from "./composer-insert.ts";

test("a snippet never glues onto the last word", () => {
  assert.equal(withSnippet("", "`a.ts`"), "`a.ts`");
  assert.equal(withSnippet("look at", "`a.ts`"), "look at `a.ts`");
  assert.equal(withSnippet("look at\n", "`a.ts`"), "look at\n`a.ts`");
});

test("an open composer gets the insert, and a closed one stops getting it", () => {
  const got: string[] = [];
  const stop = registerInserter("chat", (snippet) => got.push(snippet));

  insertIntoComposer("chat", "`x`");
  stop();

  assert.deepEqual(got, ["`x`"]);
});
