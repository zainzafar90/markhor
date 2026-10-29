import assert from "node:assert/strict";
import { test } from "node:test";

import { baseFetchNote } from "./worktree-after-create.ts";

test("a fallback says what was tried and why", () => {
  assert.equal(
    baseFetchNote({ outcome: "fell_back", reason: "offline" }, "origin/main"),
    "Couldn't fetch origin/main (offline), so this started from your local copy.",
  );
});

test("a good fetch or a local-only base stays quiet", () => {
  assert.equal(baseFetchNote({ outcome: "fetched" }, "origin/main"), null);
  assert.equal(baseFetchNote({ outcome: "no_upstream" }, "main"), null);
  assert.equal(baseFetchNote(undefined, undefined), null);
});
