import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const STRIPE =
  /inset (?:-?\d+px )?[2-9]px 0 0|inset 0 -[2-9]px 0|border-(?:left|inline-start): [2-9]px solid var\(--(?!border)/;

/* line-level markers in code and diff gutters */
const ALLOWED = new Set(["diff-comment.css:.diff-line-picked", "file-viewer.css:.file-hit"]);

function cssFiles(): string[] {
  const src = join(import.meta.dirname, "..");

  return [join(src, "styles"), join(src, "worktrees", "new-chat")].flatMap((dir) =>
    readdirSync(dir)
      .filter((name) => name.endsWith(".css"))
      .map((name) => join(dir, name)),
  );
}

function stripes(file: string): string[] {
  const name = file.split("/").pop() ?? file;

  return readFileSync(file, "utf8")
    .split("}")
    .filter((rule) => STRIPE.test(rule))
    .map((rule) => `${name}:${(rule.split("{")[0] ?? "").replace(/\/\*[^]*?\*\//g, "").trim()}`)
    .filter((id) => !ALLOWED.has(id));
}

test("no coloured side stripe on rows, banners or cards", () => {
  assert.deepEqual(cssFiles().flatMap(stripes), []);
});
