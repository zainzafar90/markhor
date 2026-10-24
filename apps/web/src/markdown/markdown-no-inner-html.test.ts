import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const SOURCE_ROOT = join(import.meta.dirname, "..");

const FORBIDDEN = ["dangerously", "SetInnerHTML"].join("");

function sourceFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);

    return entry.isDirectory() ? sourceFiles(path) : [path];
  });
}

test("no source file renders raw HTML", () => {
  const files = sourceFiles(SOURCE_ROOT).filter((path) => /\.(ts|tsx)$/.test(path));
  const offenders = files.filter((path) => readFileSync(path, "utf8").includes(FORBIDDEN));

  assert.ok(files.length > 50, "the scan found the source tree");
  assert.deepEqual(offenders, []);
});
