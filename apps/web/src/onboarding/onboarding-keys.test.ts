import assert from "node:assert/strict";
import { test } from "node:test";

import { keyAction, type KeyFacts } from "./onboarding-keys.ts";

const PLAIN: KeyFacts = {
  key: "Enter",
  target: { tag: "div", editable: false, insideDialog: false, chosen: false },
  defaultPrevented: false,
};

function press(patch: Partial<KeyFacts>, target: Partial<KeyFacts["target"]> = {}): KeyFacts {
  return { ...PLAIN, ...patch, target: { ...PLAIN.target, ...target } };
}

test("Enter on the page starts", () => {
  assert.equal(keyAction(press({})), "start");
});

test("Enter in a text field does not start, so typing is never hijacked", () => {
  assert.equal(keyAction(press({}, { tag: "input", editable: true })), "none");
});

test("Enter on a button is left to the button", () => {
  assert.equal(keyAction(press({}, { tag: "button" })), "none");
  assert.equal(keyAction(press({}, { tag: "a" })), "none");
});

test("Enter inside an open dialog is left to the dialog", () => {
  assert.equal(keyAction(press({}, { insideDialog: true })), "none");
});

test("a key something else already handled is not handled twice", () => {
  assert.equal(keyAction(press({ defaultPrevented: true })), "none");
});

test("other keys do nothing, Escape included", () => {
  assert.equal(keyAction(press({ key: "a" })), "none");
  assert.equal(keyAction(press({ key: "Escape" })), "none");
});

test("Enter on the look already chosen keeps it and starts", () => {
  assert.equal(keyAction(press({}, { tag: "button", chosen: true })), "start");
});

test("Enter on a look not yet chosen is left to the button, which chooses it", () => {
  assert.equal(keyAction(press({}, { tag: "button", chosen: false })), "none");
});
