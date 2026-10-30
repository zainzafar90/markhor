import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { THEME_STORAGE_KEY } from "../theme/theme-choice.ts";
import { DRAFT_PREFIX } from "../composer/composer-draft.ts";
import { SHORTCUTS_KEY } from "../shortcuts/shortcut-storage.ts";

const SRC = join(import.meta.dirname, "..");
const INDEX_HTML = join(SRC, "..", "index.html");
const SELF = import.meta.filename;
const REPO_URL = "github.com/zainzafar90/zenro";
const STORAGE_CALL = /\b(?:getItem|setItem|removeItem)\(\s*["'`]([^"'`$]+)/g;
const COOKIE_WRITE = /cookie\s*=\s*["'`]([^=;"'`$]+)=/g;
const NAMED_CHANNEL = /\b(?:BroadcastChannel|CustomEvent|Event)\(\s*["'`]([^"'`$]+)/g;

function sourceFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);

    if (statSync(path).isDirectory()) {
      return sourceFiles(path);
    }

    return /\.(?:tsx?|html)$/.test(name) && path !== SELF ? [path] : [];
  });
}

function allFiles(): string[] {
  return [...sourceFiles(SRC), INDEX_HTML];
}

function namesIn(pattern: RegExp, text: string): string[] {
  return [...text.matchAll(pattern)].flatMap((match) => (match[1] === undefined ? [] : [match[1]]));
}

/* a dotted product prefix other than markhor */
function isForeignPrefix(name: string): boolean {
  return /^[a-z][\w-]*[.:]/.test(name) && !name.startsWith("markhor.");
}

function foreignNames(files: string[]): string[] {
  return files.flatMap((file) => {
    const text = readFileSync(file, "utf8");
    const names = [STORAGE_CALL, COOKIE_WRITE, NAMED_CHANNEL].flatMap((pattern) =>
      namesIn(pattern, text),
    );

    return names.filter(isForeignPrefix).map((name) => `${file}: ${name}`);
  });
}

function zenroLines(files: string[]): string[] {
  return files.flatMap((file) =>
    readFileSync(file, "utf8")
      .split("\n")
      .filter((line) => line.replaceAll(REPO_URL, "").toLowerCase().includes("zenro"))
      .map((line) => `${file}: ${line.trim()}`),
  );
}

test("browser storage names use the markhor spelling", () => {
  assert.equal(THEME_STORAGE_KEY, "markhor.theme");
  assert.equal(DRAFT_PREFIX, "markhor.draft:");
  assert.equal(SHORTCUTS_KEY, "markhor.shortcuts");
});

test("no web source or boot script names a storage key, cookie or message outside markhor", () => {
  assert.deepEqual(foreignNames(allFiles().filter((file) => !/\.test\.tsx?$/.test(file))), []);
});

test("no web source or boot script spells the old product name", () => {
  assert.deepEqual(zenroLines(allFiles()), []);
});

test("the scan sees a foreign storage key, cookie and message name", () => {
  const sample = [
    'localStorage.getItem("zenro.theme");',
    'document.cookie = "zenro.sid=1";',
    'new BroadcastChannel("zenro.ready");',
  ].join("\n");
  const found = [STORAGE_CALL, COOKIE_WRITE, NAMED_CHANNEL].flatMap((pattern) =>
    namesIn(pattern, sample),
  );

  assert.deepEqual(found, ["zenro.theme", "zenro.sid", "zenro.ready"]);
});
