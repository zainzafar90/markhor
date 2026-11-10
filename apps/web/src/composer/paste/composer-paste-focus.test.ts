import assert from "node:assert/strict";
import { test } from "node:test";

import { ownsPaste, stealsPaste } from "./composer-paste-focus.ts";

class FakeElement {
  readonly selfMatches: boolean;
  constructor(selfMatches: boolean) {
    this.selfMatches = selfMatches;
  }
  closest(): FakeElement | null {
    return this.selfMatches ? this : null;
  }
}

Reflect.set(globalThis, "Element", FakeElement);

const box = (over: object = {}) => ({ disabled: false, readOnly: false, ...over }) as never;

test("a paste on the bare page goes to the composer", () => {
  assert.equal(stealsPaste(new FakeElement(false) as never, box()), true);
  assert.equal(stealsPaste(null, box()), true);
});

test("a field, dialog or terminal keeps its own paste", () => {
  assert.equal(ownsPaste(new FakeElement(true) as never), true);
  assert.equal(stealsPaste(new FakeElement(true) as never, box()), false);
});

test("no composer, or a locked one, takes nothing", () => {
  assert.equal(stealsPaste(null, null), false);
  assert.equal(stealsPaste(null, box({ disabled: true })), false);
  assert.equal(stealsPaste(null, box({ readOnly: true })), false);
});
