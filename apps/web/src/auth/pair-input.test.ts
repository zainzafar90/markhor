import assert from "node:assert/strict";
import { test } from "node:test";

import { OTHER_SERVER_REASON, readPairInput, reasonHint, SWITCH_HINT } from "./pair-input.ts";

const HERE = "https://box.ts.net";

test("a pasted pairing link gives its one-use code", () => {
  assert.deepEqual(readPairInput(` ${HERE}/#pair=c0de \n`, HERE), { kind: "code", code: "c0de" });
});

test("a pasted token link gives its token", () => {
  assert.deepEqual(readPairInput(`${HERE}/#token=markhor_x`, HERE), {
    kind: "token",
    token: "markhor_x",
  });
});

test("plain text is a token", () => {
  assert.deepEqual(readPairInput("  markhor_x ", HERE), { kind: "token", token: "markhor_x" });
});

test("a link for another server is refused", () => {
  const result = readPairInput("https://other.ts.net/#pair=c0de", HERE);

  assert.equal(result.kind, "invalid");
});

test("a link with no code or token is refused", () => {
  assert.equal(readPairInput(`${HERE}/`, HERE).kind, "invalid");
});

test("pairing params are found in any order", () => {
  assert.deepEqual(readPairInput(`${HERE}/#x=1&pair=c0de`, HERE), { kind: "code", code: "c0de" });
  assert.deepEqual(readPairInput(`${HERE}/#x=1&token=markhor_x&y=2`, HERE), {
    kind: "token",
    token: "markhor_x",
  });
});

test("the switch hint shows only in the desktop app, only for another server's link", () => {
  assert.equal(reasonHint(OTHER_SERVER_REASON, true), SWITCH_HINT);
  assert.equal(reasonHint(OTHER_SERVER_REASON, false), null);
  assert.equal(reasonHint("That link is not valid.", true), null);
  assert.equal(reasonHint(null, true), null);
});
