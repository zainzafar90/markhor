import assert from "node:assert/strict";
import { test } from "node:test";

import { paletteSections, type PaletteSources } from "../palette/palette-model.ts";
import { recordUse, type FrecencyTable } from "../palette/palette-frecency.ts";
import { fileDir, fileItems, fileLanguage, fileName, FILE_LIMIT } from "./file-items.ts";
import { filesNote } from "./file-note.ts";

const NOW = Date.parse("2026-10-25T12:00:00Z");
const FILES = [
  "README.md",
  "src/app/app-root.tsx",
  "src/lib/domain.ts",
  "src/main.tsx",
  "docs/main.md",
];

function sources(files: readonly string[]): PaletteSources {
  return {
    actions: [],
    chats: [],
    projects: [],
    settings: [],
    themes: [],
    hits: [],
    files: fileItems("e", "c", files),
    bookmarks: [],
  };
}

const paths = (query: string, frecency: FrecencyTable = new Map()): string[] =>
  paletteSections("files", query, sources(FILES), { frecency, now: NOW }).flatMap((section) =>
    section.items.map((item) => (item.target.kind === "file" ? item.target.path : "")),
  );

test("a name prefix outranks a match inside a word", () => {
  assert.deepEqual(paths("main"), ["src/main.tsx", "docs/main.md", "src/lib/domain.ts"]);
});

test("words can name the folder and the file together", () => {
  assert.deepEqual(paths("app root"), ["src/app/app-root.tsx"]);
  assert.deepEqual(paths("src/app"), ["src/app/app-root.tsx"]);
});

test("with no query, recently opened files come first", () => {
  const used = recordUse(new Map(), "file:e:c:docs/main.md", NOW);

  assert.equal(paths("", used)[0], "docs/main.md");
});

test("results are capped so huge repos stay fast", () => {
  const many = Array.from({ length: FILE_LIMIT + 50 }, (_, at) => `src/f${at}.ts`);
  const shown = paletteSections("files", "src", sources(many), { frecency: new Map(), now: NOW });

  assert.equal(shown[0]?.items.length, FILE_LIMIT);
});

test("path parts and grammar come from the path", () => {
  assert.equal(fileName("src/a/b.test.ts"), "b.test.ts");
  assert.equal(fileDir("src/a/b.ts"), "src/a");
  assert.equal(fileDir("README.md"), "");
  assert.equal(fileLanguage("src/main.RS"), "rs");
  assert.equal(fileLanguage("Makefile"), null);
  assert.equal(fileLanguage(".env"), null);
});

test("the note tells loading, failure, empty and cut listings apart", () => {
  assert.equal(filesNote({ kind: "loading" }, true, "")?.text, "Listing files…");
  assert.equal(filesNote({ kind: "failed", message: "gone" }, true, "x")?.retry, true);
  assert.equal(
    filesNote({ kind: "ready", truncated: false, count: 0 }, true, "")?.text,
    "This folder has no files",
  );
  assert.equal(
    filesNote({ kind: "ready", truncated: false, count: 9 }, true, "zz")?.text,
    "No matching files",
  );
  assert.equal(
    filesNote({ kind: "ready", truncated: true, count: 25000 }, false, "")?.text,
    "Listing stopped at 25,000 files",
  );
});
