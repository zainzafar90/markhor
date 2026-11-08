import assert from "node:assert/strict";
import { test } from "node:test";

import { editorDirty, setEditorDirty, subscribeEditorDirty } from "./file-editor-dirty-store.ts";

test("subscribers hear a change once and the value follows", () => {
  let heard = 0;
  const stop = subscribeEditorDirty(() => {
    heard += 1;
  });

  setEditorDirty(true);
  setEditorDirty(true);

  assert.equal(editorDirty(), true);
  assert.equal(heard, 1);

  setEditorDirty(false);
  stop();
  setEditorDirty(true);

  assert.equal(heard, 2);

  setEditorDirty(false);
});
