import assert from "node:assert/strict";
import { test } from "node:test";

import { withoutSecrets } from "./error-secrets.ts";

const SIZE = 256 * 1024;
const LIMIT_MS = 150;

const LINES: ReadonlyArray<[string, string]> = [
  ["unbroken letters", "a".repeat(SIZE)],
  ["repeated a=b", "a=b ".repeat(SIZE / 4)],
  ["dotted words", "a.".repeat(SIZE / 2)],
  ["only dots", ".".repeat(SIZE)],
  ["dots between letters", `a${".".repeat(SIZE)}a`],
  ["mixed case run", "Ab1".repeat(SIZE / 3)],
  ["repeated jwt head", "eyJ".repeat(SIZE / 3)],
  ["repeated flags", "--a ".repeat(SIZE / 4)],
  ["repeated quoted keys", '"a":"b",'.repeat(SIZE / 8)],
  ["unbroken secret word", "password".repeat(SIZE / 8)],
  ["repeated secret pairs", "token=a ".repeat(SIZE / 8)],
  ["repeated escaped pairs", '\\"password\\":\\"x\\",'.repeat(SIZE / 16)],
  ["repeated unclosed flags", '--note "x --password '.repeat(SIZE / 20)],
];

for (const [name, line] of LINES) {
  test(`masking stays fast: ${name}`, () => {
    const started = performance.now();

    withoutSecrets(line);

    const took = performance.now() - started;

    assert.ok(took < LIMIT_MS, `${name} took ${took.toFixed(0)} ms`);
  });
}
