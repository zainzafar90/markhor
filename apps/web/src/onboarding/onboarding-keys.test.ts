import assert from "node:assert/strict";
import { test } from "node:test";

import { keyAction, type KeyFacts } from "./onboarding-keys.ts";

const PLAIN: KeyFacts = {
  key: "Enter",
  step: "look",
  target: {
    tag: "div",
    editable: false,
    insideTerminal: false,
    insideDialog: false,
    chosen: false,
  },
  defaultPrevented: false,
};

function press(patch: Partial<KeyFacts>, target: Partial<KeyFacts["target"]> = {}): KeyFacts {
  return { ...PLAIN, ...patch, target: { ...PLAIN.target, ...target } };
}

test("Enter on the page runs the primary button", () => {
  assert.equal(keyAction(press({})), "primary");
});

test("Enter in a text field does not run the primary button, so typing is never hijacked", () => {
  assert.equal(keyAction(press({}, { tag: "input", editable: true })), "none");
});

test("Enter on a button is left to the button, so a focused Back does not also Continue", () => {
  assert.equal(keyAction(press({}, { tag: "button" })), "none");
  assert.equal(keyAction(press({}, { tag: "a" })), "none");
});

test("Escape in a text field is left to the field, so it never throws away a step by accident", () => {
  assert.equal(keyAction(press({ key: "Escape" }, { tag: "input", editable: true })), "none");
});

test("Escape goes back on a numbered step", () => {
  assert.equal(keyAction(press({ key: "Escape" })), "back");
});

test("Escape does nothing on welcome or done, because there is nowhere to go back to", () => {
  assert.equal(keyAction(press({ key: "Escape", step: "welcome" })), "none");
  assert.equal(keyAction(press({ key: "Escape", step: "done" })), "none");
});

test("Escape inside the sign-in terminal belongs to the terminal", () => {
  assert.equal(keyAction(press({ key: "Escape" }, { insideTerminal: true })), "none");
});

test("Escape inside an open dialog closes the dialog, not the step", () => {
  assert.equal(keyAction(press({ key: "Escape" }, { insideDialog: true })), "none");
});

test("a key something else already handled is not handled twice", () => {
  assert.equal(keyAction(press({ defaultPrevented: true })), "none");
});

test("other keys do nothing", () => {
  assert.equal(keyAction(press({ key: "a" })), "none");
});

test("Enter on the option already chosen keeps it and runs the primary button", () => {
  assert.equal(keyAction(press({}, { tag: "button", chosen: true })), "primary");
});

test("Enter on an option not yet chosen is left to the button, which chooses it", () => {
  assert.equal(keyAction(press({}, { tag: "button", chosen: false })), "none");
});
