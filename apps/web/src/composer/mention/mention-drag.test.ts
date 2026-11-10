import assert from "node:assert/strict";
import { test } from "node:test";

import {
  MENTION_DRAG_TYPE,
  allowReferenceRoot,
  mentionSnippet,
  safeMentionPath,
  writeMentionDrag,
} from "./mention-drag.ts";
import { treeMention } from "../../file-tree/file-tree-roots.ts";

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

test("a reference-folder drag arrives as its absolute path", () => {
  const dragged = new Map<string, string>();
  const data = {
    setData: (type: string, value: string) => dragged.set(type, value),
  } as unknown as DataTransfer;

  allowReferenceRoot("/home/z/docs/");
  writeMentionDrag(data, treeMention("/home/z/docs/", "/home/z/docs", "a.md") ?? "", "file");
  assert.equal(
    mentionSnippet(transfer(dragged.get(MENTION_DRAG_TYPE) ?? "")),
    "@/home/z/docs/a.md ",
  );
  assert.equal(mentionSnippet(transfer("/home/z/docs/sub/")), "@/home/z/docs/sub/ ");
});

test("absolute paths outside reference roots or with traversal are refused", () => {
  allowReferenceRoot("/home/z/docs");

  for (const path of ["/etc/passwd", "/home/z/docsx/a", "/home/z/docs/../x", "/home/z/docs//a"]) {
    assert.equal(safeMentionPath(path), null, path);
  }
});
