import assert from "node:assert/strict";
import { test } from "node:test";

import { bitLengthBytes, sha256 } from "./resend-sha256.ts";

function hex(bytes: Uint8Array): string {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

test("the known answers for empty, short and two-block input", () => {
  const text = new TextEncoder();

  assert.equal(
    hex(sha256(new Uint8Array())),
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  );
  assert.equal(
    hex(sha256(text.encode("abc"))),
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  );
  assert.equal(
    hex(sha256(text.encode("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"))),
    "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
  );
});

test("it agrees with SubtleCrypto on lengths around the block edge", async () => {
  for (const length of [55, 56, 63, 64, 65, 119, 120, 200]) {
    const input = Uint8Array.from({ length }, (_, index) => (index * 7) % 251);
    const subtle = new Uint8Array(await crypto.subtle.digest("SHA-256", input));

    assert.deepEqual(sha256(input), subtle);
  }
});

test("the length is a full 64-bit count of bits, not its low 32 bits", () => {
  assert.deepEqual([...bitLengthBytes(0)], [0, 0, 0, 0, 0, 0, 0, 0]);
  assert.deepEqual([...bitLengthBytes(3)], [0, 0, 0, 0, 0, 0, 0, 24]);
  /* 2^29 bytes is 2^32 bits: the high word is the first to be set */
  assert.deepEqual([...bitLengthBytes(2 ** 29)], [0, 0, 0, 1, 0, 0, 0, 0]);
  assert.deepEqual([...bitLengthBytes(2 ** 29 + 1)], [0, 0, 0, 1, 0, 0, 0, 8]);
  assert.deepEqual([...bitLengthBytes(2 ** 40)], [0, 0, 8, 0, 0, 0, 0, 0]);
});
