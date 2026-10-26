import assert from "node:assert/strict";
import { test } from "node:test";

import { decodeBase64, encodeBytes, encodeText } from "./terminal-base64.ts";

test("bytes survive a round trip including values above 127", () => {
  const bytes = Uint8Array.from([0, 1, 127, 128, 200, 255]);

  assert.deepEqual(decodeBase64(encodeBytes(bytes)), bytes);
});

test("text is sent as utf-8 so multi-byte characters stay whole", () => {
  assert.equal(encodeText("é€"), "w6nigqw=");
  assert.deepEqual(decodeBase64("w6nigqw="), new TextEncoder().encode("é€"));
});

test("a 200 KB payload encodes without overflowing the call stack", () => {
  const bytes = new Uint8Array(200_000).fill(65);

  assert.equal(decodeBase64(encodeBytes(bytes)).length, 200_000);
});

test("bad base64 throws so corrupt output is never written to the screen", () => {
  assert.throws(() => decodeBase64("***"));
});
