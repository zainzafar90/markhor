import assert from "node:assert/strict";
import { test } from "node:test";

import { cutNote } from "./mention-notes.ts";

const none = { entries: [], more: false };

test("an empty search of a cut listing says it is incomplete, spaces or not", () => {
  const load = { kind: "ready", truncated: true, count: 25_000 } as const;

  assert.equal(cutNote(load, none, "zzz"), "No match in the first 25,000 files only");
  assert.equal(cutNote(load, none, "a b"), "No match in the first 25,000 files only");
});

test("an empty search of a whole listing says no matching files", () => {
  const load = { kind: "ready", truncated: false, count: 10 } as const;

  assert.equal(cutNote(load, none, "zzz"), "No matching files");
  assert.equal(cutNote(load, none, "a b"), null);
});
