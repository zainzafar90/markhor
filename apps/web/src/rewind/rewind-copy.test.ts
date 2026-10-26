import assert from "node:assert/strict";
import { test } from "node:test";

import { REWIND_COPY, resendCopy } from "./rewind-copy.ts";

test("the confirm names the turns after the one resent, as the spec words it", () => {
  const copy = resendCopy("Retry this turn");

  assert.equal(copy.summary(4), "This hides the 3 turns after it, then the message is sent.");
  assert.equal(copy.summary(2), "This hides the 1 turn after it, then the message is sent.");
});

test("a lone turn says it folds away, not that it hides turns after it", () => {
  assert.equal(
    resendCopy("Retry this turn").summary(1),
    "This turn folds away, then the message is sent.",
  );
});

test("the resend buttons say files stay or go and that a send follows", () => {
  const copy = resendCopy("Send the edited message");

  assert.equal(copy.chatOnly, "Keep current files and send");
  assert.equal(copy.chatAndFiles, "Restore files and send");
});

test("a plain rewind still says the message returns to the composer", () => {
  assert.match(REWIND_COPY.summary(2), /comes back in the composer/);
});
