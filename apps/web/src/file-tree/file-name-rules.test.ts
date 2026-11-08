import assert from "node:assert/strict";
import { test } from "node:test";

import { baseName, folderOf, joinPath, nameProblem } from "./file-name-rules.ts";

test("a plain name is sent and the rest is the server's call", () => {
  assert.equal(nameProblem("notes.md"), null);
  assert.equal(nameProblem(".env"), null);
  assert.equal(nameProblem("my file.txt"), null);
});

test("empty, dotted, slashed and over-long names are refused here", () => {
  assert.equal(nameProblem(""), "Enter a name.");
  assert.equal(nameProblem("."), "That name is not allowed.");
  assert.equal(nameProblem(".."), "That name is not allowed.");
  assert.equal(nameProblem("a/b"), "A name cannot contain a slash.");
  assert.equal(nameProblem("a\0b"), "A name cannot contain a slash.");
  assert.equal(nameProblem("é".repeat(128)), "That name is too long.");
  assert.equal(nameProblem("é".repeat(127)), null);
});

test("paths split and join at the last slash", () => {
  assert.equal(folderOf("src/app/main.ts"), "src/app");
  assert.equal(folderOf("README.md"), "");
  assert.equal(baseName("src/app/main.ts"), "main.ts");
  assert.equal(baseName("README.md"), "README.md");
  assert.equal(joinPath("", "a.ts"), "a.ts");
  assert.equal(joinPath("src", "a.ts"), "src/a.ts");
});
