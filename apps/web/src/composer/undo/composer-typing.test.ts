import assert from "node:assert/strict";
import { test } from "node:test";

import { pushTyped, TYPING_PAUSE_MS } from "./composer-typing.ts";
import { pushEntry, type UndoEntry } from "./composer-undo.ts";

function type(texts: string[], gaps: number[] = []): UndoEntry[] {
  let stack: UndoEntry[] = [];
  let now = 0;

  texts.forEach((after, i) => {
    now += gaps[i] ?? 10;
    stack = pushTyped(stack, texts[i - 1] ?? "", after, now, pushEntry);
  });

  return stack;
}

test("continuous letters are one entry", () => {
  const stack = type(["h", "he", "hel", "hell"]);

  assert.equal(stack.length, 1);
  assert.equal(stack[0]?.before, "");
  assert.equal(stack[0]?.after, "hell");
});

test("a pause starts a new entry", () => {
  const stack = type(["a", "ab", "abc"], [10, 10, TYPING_PAUSE_MS + 1]);

  assert.deepEqual(
    stack.map((e) => e.after),
    ["ab", "abc"],
  );
});

test("a space after a word starts a new entry", () => {
  const stack = type(["hi", "hi ", "hi y"]);

  assert.deepEqual(
    stack.map((e) => e.after),
    ["hi", "hi y"],
  );
});

test("backspaces group apart from typing", () => {
  const stack = type(["abc", "ab", "a"]);

  assert.deepEqual(
    stack.map((e) => [e.before, e.after]),
    [
      ["", "abc"],
      ["abc", "a"],
    ],
  );
});

test("a caret jump starts a new entry", () => {
  const stack = type(["ab", "Xab"]);

  assert.equal(stack.length, 2);
});

test("paste and chip inserts are their own entries", () => {
  let stack = type(["ab"]);

  stack = pushTyped(stack, "ab", "ab@file.ts ", 20, pushEntry);
  stack = pushTyped(stack, "ab@file.ts ", "ab@file.ts c", 30, pushEntry);

  assert.deepEqual(
    stack.map((e) => e.after),
    ["ab", "ab@file.ts ", "ab@file.ts c"],
  );
});

test("an entry made by set never absorbs typing", () => {
  const set: UndoEntry = { before: "a", caret: 1, after: "a @x " };
  const stack = pushTyped([set], "a @x ", "a @x y", 5, pushEntry);

  assert.equal(stack.length, 2);
  assert.deepEqual(stack[0], set);
});
