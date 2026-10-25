import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const STYLES = import.meta.dirname;

const MOTION_LINE = /\b(transition|animation)[a-z-]*\s*:/;

const RAW_TIME = /(?<![\w-])\d*\.?\d+m?s\b/;

const RAW_CURVE = /cubic-bezier\(/;

test("component motion uses the shared tokens, so timing stays one system", () => {
  const offenders = readdirSync(STYLES)
    .filter((file) => file.endsWith(".css") && file !== "tokens.css")
    .flatMap((file) =>
      readFileSync(join(STYLES, file), "utf8")
        .split(/;|\n\n/)
        .filter((rule) => MOTION_LINE.test(rule))
        .filter((rule) => RAW_TIME.test(rule) || RAW_CURVE.test(rule))
        .map((rule) => `${file}: ${rule.trim()}`),
    );

  assert.deepEqual(offenders, []);
});
