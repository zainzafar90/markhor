import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const GENERATOR = new URL("../../../../scripts/mobile/gen-tokens.ts", import.meta.url).pathname;

test("phone colour copies match the web palette", () => {
  const run = spawnSync(process.execPath, ["--experimental-strip-types", GENERATOR, "--check"], {
    encoding: "utf8",
  });

  assert.equal(run.status, 0, run.stderr);
});
