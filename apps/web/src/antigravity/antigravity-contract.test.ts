import assert from "node:assert/strict";
import { test } from "node:test";

import { readAntigravity } from "../contract/agent/antigravity-contract.ts";

const OLD_PAYLOAD = { status: "signed_out", version: "1.4.5", loaded: true, problem: null };

test("an older server's view without a link reads as no link", () => {
  assert.equal(readAntigravity(OLD_PAYLOAD).authorization_url, null);
});

test("the link a signing-in view carries is kept", () => {
  const url = "https://accounts.google.com/o/oauth2/v2/auth?state=a";
  const view = readAntigravity({ ...OLD_PAYLOAD, status: "signing_in", authorization_url: url });

  assert.equal(view.authorization_url, url);
});

test("a link that is not text is refused", () => {
  assert.throws(() => readAntigravity({ ...OLD_PAYLOAD, authorization_url: 7 }));
});
