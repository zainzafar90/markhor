import assert from "node:assert/strict";
import { test } from "node:test";

import { findTrigger } from "./composer-trigger.ts";

test("unquoted mention paths remain searchable at a space", () => {
  const text = "@src/a ";

  assert.equal(findTrigger(text, text.length, false)?.query, "src/a ");
});

test("quoted mention paths keep the picker open across spaces", () => {
  const text = '@"src/a b/fi';

  assert.equal(findTrigger(text, text.length, false)?.query, "src/a b/fi");
  assert.equal(findTrigger('@"src/a ', 8, false)?.query, "src/a ");
});

test("picking inside a quoted path replaces its closing quote too", () => {
  assert.deepEqual(findTrigger('@"src/a b.ts" after', 7, false), {
    kind: "mention",
    query: "src/a",
    start: 0,
    end: 13,
  });
});
