import assert from "node:assert/strict";
import { test } from "node:test";

import { MENTION_DRAG_TYPE, mentionSnippet, safeMentionPath } from "./mention-drag.ts";

function transfer(value: string): DataTransfer {
  return { getData: (type: string) => (type === MENTION_DRAG_TYPE ? value : "") } as DataTransfer;
}

test("a dropped file becomes the picker's mention", () => {
  assert.equal(mentionSnippet(transfer("src/a.ts")), "@src/a.ts ");
  assert.equal(mentionSnippet(transfer("my dir/a b.ts")), '@"my dir/a b.ts" ');
});

test("a dropped folder keeps its slash", () => {
  assert.equal(mentionSnippet(transfer("src/")), "@src/ ");
});

test("unsafe or empty paths are refused", () => {
  for (const path of ["", "/etc/passwd", "../x", "a/../b", 'a"b', "a\nb", "a//b", "./a"]) {
    assert.equal(safeMentionPath(path), null, path);
  }

  assert.equal(mentionSnippet(null), null);
  assert.equal(mentionSnippet(transfer("../x")), null);
});
