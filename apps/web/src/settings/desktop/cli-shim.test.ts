import assert from "node:assert/strict";
import { test } from "node:test";

import { shimAction, shimNote, type ShimKind, type ShimView } from "./cli-shim.ts";

function view(kind: ShimKind): ShimView {
  return {
    state: { kind, target: "/opt/x" },
    link: "/h/bin/markhor",
    binary: "/b",
    path_hint: null,
  };
}

test("each state offers the right action", () => {
  assert.equal(shimAction(view("not_installed")), "install");
  assert.equal(shimAction(view("installed")), "remove");
  assert.equal(shimAction(view("elsewhere")), "install");
  assert.equal(shimAction(view("blocked")), null);
});

test("notes name the link and where it points", () => {
  assert.match(shimNote(view("installed")), /\/h\/bin\/markhor/);
  assert.match(shimNote(view("elsewhere")), /\/opt\/x/);
  assert.match(shimNote(view("blocked")), /left alone/);
});
