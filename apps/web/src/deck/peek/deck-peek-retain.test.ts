import assert from "node:assert/strict";
import { test } from "node:test";

import { peekStep, PEEK_CLOSE_MS, type PeekState } from "./deck-peek-model.ts";

test("repeated reply keystrokes and unchanged focus retain the same peek state object", () => {
  const state: PeekState = {
    kind: "open",
    id: "a",
    via: "hover",
    leaving: true,
    focused: true,
    draft: true,
  };

  assert.equal(peekStep(state, { type: "retain", draft: true }).state, state);
  assert.equal(peekStep(state, { type: "retain", focused: true }).state, state);
  assert.equal(peekStep(state, { type: "retain" }).timer, null);

  const released = peekStep(state, { type: "retain", focused: false, draft: false });

  assert.notEqual(released.state, state);
  assert.equal(released.timer, PEEK_CLOSE_MS);
  assert.equal(peekStep(released.state, { type: "retain", draft: false }).state, released.state);
  assert.equal(peekStep(released.state, { type: "retain", draft: false }).timer, PEEK_CLOSE_MS);
});
