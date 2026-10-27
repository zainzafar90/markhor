import assert from "node:assert/strict";
import { test } from "node:test";

import { readPairInput } from "./pair-input.ts";

const HERE = "https://box.ts.net";

test("a pasted pairing link gives its one-use code", () => {
  assert.deepEqual(readPairInput(` ${HERE}/#pair=c0de \n`, HERE), { kind: "code", code: "c0de" });
});

test("a pasted token link gives its token", () => {
  assert.deepEqual(readPairInput(`${HERE}/#token=zenro_x`, HERE), {
    kind: "token",
    token: "zenro_x",
  });
});

test("plain text is a token", () => {
  assert.deepEqual(readPairInput("  zenro_x ", HERE), { kind: "token", token: "zenro_x" });
});

test("a link for another server is refused", () => {
  const result = readPairInput("https://other.ts.net/#pair=c0de", HERE);

  assert.equal(result.kind, "invalid");
});

test("a link with no code or token is refused", () => {
  assert.equal(readPairInput(`${HERE}/`, HERE).kind, "invalid");
});
