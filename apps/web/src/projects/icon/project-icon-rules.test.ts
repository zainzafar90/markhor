import assert from "node:assert/strict";
import { test } from "node:test";

import { choiceOf, draftOf, emojiProblem, pathProblem } from "./project-icon-rules.ts";

test("only a short run of symbols passes as an emoji", () => {
  for (const good of ["🦌", "🧑‍💻", "🇵🇰"]) {
    assert.equal(emojiProblem(good), null, good);
  }

  for (const bad of ["", "  ", "a", "7", "🦌 x", "🦌🦌🦌🦌🦌🦌🦌🦌🦌"]) {
    assert.notEqual(emojiProblem(bad), null, bad);
  }
});

test("a repo path stays inside the project", () => {
  assert.equal(pathProblem("public/logo.png"), null);

  for (const bad of ["", "/etc/hosts", "../logo.png", "a/../../b.png"]) {
    assert.notEqual(pathProblem(bad), null, bad);
  }
});

test("the emoji wins, an empty draft clears, and a choice fills the draft back", () => {
  assert.deepEqual(choiceOf({ emoji: "🦌", path: "a.png" }), { kind: "emoji", emoji: "🦌" });
  assert.deepEqual(choiceOf({ emoji: "", path: " a.png " }), { kind: "file", path: "a.png" });
  assert.equal(choiceOf({ emoji: " ", path: "" }), null);
  assert.deepEqual(draftOf({ kind: "file", path: "a.png" }), { emoji: "", path: "a.png" });
  assert.deepEqual(draftOf(undefined), { emoji: "", path: "" });
});
