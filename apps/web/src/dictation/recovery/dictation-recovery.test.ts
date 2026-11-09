import assert from "node:assert/strict";
import { test } from "node:test";

import { notSavedNotice } from "../dictation-notice.ts";
import {
  dismissRecovered,
  keepRecovered,
  recoveredFor,
  subscribeRecovered,
} from "./dictation-recovery.ts";

test("kept words stay for their chat and no other", () => {
  keepRecovered("r-a", notSavedNotice("one"));

  assert.deepEqual(recoveredFor("r-a"), [notSavedNotice("one")]);
  assert.deepEqual(recoveredFor("r-b"), []);
  dismissRecovered("r-a");
});

test("dismiss drops the oldest and keeps the rest", () => {
  keepRecovered("r-c", notSavedNotice("one"));
  keepRecovered("r-c", notSavedNotice("two"));
  dismissRecovered("r-c");

  assert.deepEqual(recoveredFor("r-c"), [notSavedNotice("two")]);
  dismissRecovered("r-c");
  assert.deepEqual(recoveredFor("r-c"), []);
});

test("a mounted composer hears words kept for its chat", () => {
  let heard = 0;
  const stop = subscribeRecovered("r-d", () => (heard += 1));

  keepRecovered("r-d", notSavedNotice("x"));
  stop();
  keepRecovered("r-d", notSavedNotice("y"));

  assert.equal(heard, 1);
  dismissRecovered("r-d");
  dismissRecovered("r-d");
});
