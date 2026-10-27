import assert from "node:assert/strict";
import { test } from "node:test";

import {
  clearEditDraft,
  editDraftKey,
  readEditDraft,
  writeEditDraft,
} from "./message-edit-drafts.ts";

test("an open edit is found again until it is cleared", () => {
  const key = editDraftKey("chat", "block");

  assert.equal(readEditDraft(key), null);
  writeEditDraft(key, "half typed");
  assert.equal(readEditDraft(key), "half typed");
  assert.equal(readEditDraft(editDraftKey("chat", "other")), null);
  clearEditDraft(key);
  assert.equal(readEditDraft(key), null);
});

test("an emptied edit is still an open edit", () => {
  const key = editDraftKey("chat", "emptied");

  writeEditDraft(key, "");
  assert.equal(readEditDraft(key), "");
  clearEditDraft(key);
});
