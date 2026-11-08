import assert from "node:assert/strict";
import { test } from "node:test";

import { recoveryNote } from "./transfer-progress.ts";
import { readFailure, startFailure } from "./transfer-run-state.ts";

function noteOf(run: ReturnType<typeof readFailure>): string | null {
  return recoveryNote(run.message, run.recover);
}

test("a failed read of the resumed move recovers that move's own id", () => {
  const run = readFailure("old", "the hub did not answer");

  assert.equal(run.recover, "old");
  assert.equal(noteOf(run), "the hub did not answer");
});

test("a replacement that fails to start never offers recovery of the previous move", () => {
  const run = startFailure("could not start");

  assert.equal(run.recover, null);
  assert.equal(noteOf(run), null);
});
