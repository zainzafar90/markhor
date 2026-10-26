import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const ROOT = join(import.meta.dirname, "..");
const OWNER = join(import.meta.dirname, "use-image-source.ts");

function sourceFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);

    return entry.isDirectory() ? sourceFiles(path) : [path];
  });
}

test("file images get blob urls only through the shared svg-safe hook", () => {
  const readers = [...sourceFiles(join(ROOT, "files")), ...sourceFiles(join(ROOT, "markdown"))]
    .filter((path) => /\.tsx?$/.test(path) && !path.endsWith(".test.ts"))
    .filter((path) => path !== OWNER);
  const offenders = readers.filter((path) =>
    readFileSync(path, "utf8").includes("createObjectURL"),
  );

  assert.ok(readers.length > 50, "the scan found the source trees");
  assert.deepEqual(offenders, []);
});
