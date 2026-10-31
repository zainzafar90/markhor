import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const REPO = fileURLToPath(new URL("../../../../", import.meta.url));
const ROOTS = ["crates", "apps/web/src", "apps/desktop", "tools", "scripts"];
const SKIP = new Set(["node_modules", "target", "dist", "gen", "fixtures"]);
const SOURCE = /\.(rs|ts|tsx|css|mjs|js)$/;
const MAX_WORDS = 8;

function sourceFiles(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = `${folder}/${entry.name}`;

    if (entry.isDirectory()) {
      return SKIP.has(entry.name) ? [] : sourceFiles(path);
    }

    return SOURCE.test(entry.name) ? [path] : [];
  });
}

/* quotes and regex classes can hide slash star */
function opensComment(before: string): boolean {
  const quotes = before.split('"').length - 1;

  return quotes % 2 === 0 && !/[\w/"'`[]$/.test(before);
}

function longComments(text: string): string[] {
  const found: string[] = [];
  let from = 0;

  while (from < text.length) {
    const start = text.indexOf("/*", from);

    if (start < 0) {
      break;
    }

    const lineStart = text.lastIndexOf("\n", start) + 1;
    const end = text.indexOf("*/", start + 2);

    if (end < 0 || text[start + 2] === "*" || !opensComment(text.slice(lineStart, start))) {
      from = start + 2;
      continue;
    }

    const body = text.slice(start + 2, end).trim();

    if (!body.startsWith("oxlint-") && body.split(/\s+/).length > MAX_WORDS) {
      found.push(body);
    }

    from = end + 2;
  }

  return found;
}

test("longComments finds a long comment and ignores strings", () => {
  assert.deepEqual(longComments('const a = "src/*.ts"; /* short */'), []);
  assert.deepEqual(longComments("/* one two three four five six seven eight nine */"), [
    "one two three four five six seven eight nine",
  ]);
  assert.deepEqual(longComments("const root = /^[/*]+$/; /* fine */"), []);
});

test("no source comment runs past eight words", () => {
  const over = ROOTS.flatMap((root) => sourceFiles(`${REPO}${root}`)).flatMap((file) =>
    longComments(readFileSync(file, "utf8")).map((body) => `${file.slice(REPO.length)}: ${body}`),
  );

  assert.deepEqual(over, []);
});
