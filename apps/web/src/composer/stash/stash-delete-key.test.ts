import assert from "node:assert/strict";
import { test } from "node:test";

import { deletesStash } from "./stash-delete-key.ts";

test("Mod+Backspace deletes a focused stash entry, never IME or ordinary Backspace", () => {
  const event = {
    key: "Backspace",
    metaKey: false,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    isComposing: false,
  };

  assert.equal(deletesStash(event), false);
  assert.equal(deletesStash({ ...event, metaKey: true }), true);
  assert.equal(deletesStash({ ...event, ctrlKey: true }), true);
  assert.equal(deletesStash({ ...event, metaKey: true, isComposing: true }), false);
  assert.equal(deletesStash({ ...event, metaKey: true, keyCode: 229 }), false);
  assert.equal(deletesStash({ ...event, metaKey: true, altKey: true }), false);
});
