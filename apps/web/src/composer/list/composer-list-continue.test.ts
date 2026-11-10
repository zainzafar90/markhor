import assert from "node:assert/strict";
import { test } from "node:test";

import { continueList } from "./composer-list-continue.ts";
import { continuesList } from "./composer-list-keys.ts";

const end = (text: string) => continueList(text, text.length, text.length);

test("a dash item continues with a dash", () => {
  assert.deepEqual(end("- one"), { text: "- one\n- ", caret: 8 });
});

test("a star item continues with a star and keeps indent", () => {
  assert.deepEqual(end("  * one"), { text: "  * one\n  * ", caret: 12 });
});

test("a numbered item counts up", () => {
  assert.equal(end("1. one")?.text, "1. one\n2. ");
  assert.equal(end("9. nine")?.text, "9. nine\n10. ");
});

test("a task item continues with an unchecked box", () => {
  assert.equal(end("- [x] done")?.text, "- [x] done\n- [ ] ");
});

test("an empty item ends the list", () => {
  assert.deepEqual(end("- one\n- "), { text: "- one\n", caret: 6 });
  assert.deepEqual(end("- [ ] "), { text: "", caret: 0 });
  assert.equal(end("1. a\n2. ")?.text, "1. a\n");
});

test("plain lines, selections and mid-line carets are left alone", () => {
  assert.equal(end("hello"), null);
  assert.equal(end("-no space"), null);
  assert.equal(end("1.5 apples"), null);
  assert.equal(continueList("- one", 0, 5), null);
  assert.equal(continueList("- one two", 5, 5), null);
});

test("the middle of a text continues only that line", () => {
  assert.deepEqual(continueList("- a\nrest", 3, 3), { text: "- a\n- \nrest", caret: 6 });
});

const ENTER = {
  key: "Enter",
  altKey: false,
  ctrlKey: false,
  metaKey: false,
  defaultPrevented: false,
  keyCode: 13,
  isComposing: false,
};

test("Enter continues a list only when nothing else claimed it", () => {
  assert.equal(continuesList(ENTER), true);
  assert.equal(continuesList({ ...ENTER, defaultPrevented: true }), false);
  assert.equal(continuesList({ ...ENTER, isComposing: true }), false);
  assert.equal(continuesList({ ...ENTER, keyCode: 229 }), false);
  assert.equal(continuesList({ ...ENTER, metaKey: true }), false);
  assert.equal(continuesList({ ...ENTER, key: "a" }), false);
});
