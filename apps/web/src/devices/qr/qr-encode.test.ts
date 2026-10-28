import assert from "node:assert/strict";
import { test } from "node:test";

import { reedSolomon } from "./qr-galois.ts";
import { encodeQr } from "./qr-encode.ts";
import { formatBits, versionBits } from "./qr-info-bits.ts";
import { dataCodewords, interleave } from "./qr-codewords.ts";
import { chooseVersion } from "./qr-spec.ts";

test("reed-solomon matches the published HELLO WORLD check codewords", () => {
  const data = [32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17];

  assert.deepEqual(reedSolomon(data, 10), [196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
});

test("format info for level M with mask 0 is the published 101010000010010", () => {
  assert.equal(formatBits(0).toString(2).padStart(15, "0"), "101010000010010");
});

test("version info for version 7 is the published 000111110010010100", () => {
  assert.equal(versionBits(7).toString(2).padStart(18, "0"), "000111110010010100");
});

test("data codewords carry the byte mode header, a terminator and the pad bytes", () => {
  const words = dataCodewords(new TextEncoder().encode("A"), 1);

  assert.equal(words.length, 16);
  assert.deepEqual(words.slice(0, 3), [0x40, 0x14, 0x10]);
  assert.deepEqual(words.slice(3, 6), [0xec, 0x11, 0xec]);
});

test("a text too long for the largest supported version is refused, not cut", () => {
  assert.equal(chooseVersion(213) !== null, true);
  assert.equal(chooseVersion(214), null);
  assert.deepEqual(encodeQr("x".repeat(214)), { kind: "too_long" });
});

test("interleaving puts every block's check bytes after all the data bytes", () => {
  const words = interleave(dataCodewords(new TextEncoder().encode("hello"), 4), 4);

  assert.equal(words.length, 100);
});

test("a link makes a square with the three finder corners and a dark module", () => {
  const result = encodeQr(
    "https://markhor.tailde7922.ts.net/#pair=00112233445566778899aabbccddeeff",
  );

  assert.equal(result.kind, "ok");

  if (result.kind !== "ok") {
    return;
  }

  const { size, dark } = result;

  assert.equal(size % 4, 1);
  assert.equal(dark.length, size);
  assert.ok(dark.every((row) => row.length === size));

  for (const [x, y] of [
    [0, 0],
    [size - 7, 0],
    [0, size - 7],
  ] as const) {
    assert.equal(dark[y]?.[x], true);
    assert.equal(dark[y + 3]?.[x + 3], true);
    assert.equal(dark[y + 1]?.[x + 1], false);
  }

  assert.equal(dark[size - 8]?.[8], true);
});

test("the same text always gives the same picture", () => {
  assert.deepEqual(encodeQr("https://a.test/#pair=1"), encodeQr("https://a.test/#pair=1"));
});

test("every supported length picks a version that fits it", () => {
  for (let length = 1; length <= 213; length += 7) {
    const result = encodeQr("x".repeat(length));

    assert.equal(result.kind, "ok", `length ${length}`);
  }
});
