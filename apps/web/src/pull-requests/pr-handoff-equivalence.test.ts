import assert from "node:assert/strict";
import { test } from "node:test";

import { sanitize } from "./pr-handoff-text.ts";

const HIDDEN: readonly (readonly [number, number])[] = [
  [0x00, 0x08],
  [0x0b, 0x1f],
  [0x7f, 0x9f],
  [0xad, 0xad],
  [0x61c, 0x61c],
  [0x180e, 0x180e],
  [0x200b, 0x200f],
  [0x202a, 0x202e],
  [0x2060, 0x206f],
  [0xfeff, 0xfeff],
  [0xe0000, 0xe007f],
];

function oldSanitize(text: string): string {
  const plain = text.replaceAll(/\r\n?/g, "\n").replaceAll("\t", " ");

  return Array.from(plain)
    .filter(
      (char) =>
        !HIDDEN.some(
          ([from, to]) => (char.codePointAt(0) ?? 0) >= from && (char.codePointAt(0) ?? 0) <= to,
        ),
    )
    .join("");
}

function identical(input: string): void {
  const actual = sanitize(input);
  const expected = oldSanitize(input);

  assert.equal(actual, expected);
  assert.deepEqual(Buffer.from(actual, "utf8"), Buffer.from(expected, "utf8"));
  assert.deepEqual(Buffer.from(actual, "utf16le"), Buffer.from(expected, "utf16le"));
}

test("optimized sanitizer is byte-identical to the old implementation across Unicode", () => {
  for (let start = 0; start <= 0x10ffff; start += 4096) {
    const points = Array.from({ length: Math.min(4096, 0x110000 - start) }, (_, i) => start + i);

    identical(String.fromCodePoint(...points));
  }
});

test("optimized sanitizer is byte-identical on varied text and malformed UTF-16", () => {
  const fixtures = [
    "",
    "\r\n\r\r\n\t\t",
    "a\r\nb\rc\nd\te",
    "café 漢字 😀",
    "\ud800x\udc00",
    "\udb40\udc41\udb40x\udc41",
    "https://github.com/a\u200b/b\u202e",
    "> quoted\n```ts\nconst x = true;\n```",
    "visible\t\r\n😀".repeat(10_000),
  ];

  for (const fixture of fixtures) {
    identical(fixture);
  }

  let seed = 42;

  for (let sample = 0; sample < 100; sample += 1) {
    const units: number[] = [];

    for (let index = 0; index < 1000; index += 1) {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
      units.push(seed & 0xffff);
    }

    identical(String.fromCharCode(...units));
  }
});
