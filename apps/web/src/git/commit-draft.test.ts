import assert from "node:assert/strict";
import { test } from "node:test";

import { commitDraftKey, commitDraftOf, setCommitDraft } from "./commit-draft.ts";

test("commit edits and file choices survive pane remounts per server and chat", () => {
  const key = commitDraftKey("mac", "chat");
  const draft = { edited: "Keep my message", unticked: ["a.ts"] };

  setCommitDraft(key, draft);

  assert.deepEqual(commitDraftOf(key), draft);
  assert.equal(commitDraftOf(commitDraftKey("vps", "chat")), null);
  assert.equal(commitDraftOf(commitDraftKey("mac", "other")), null);
  assert.notEqual(commitDraftKey("a/b", "c"), commitDraftKey("a", "b/c"));

  setCommitDraft(key, null);

  assert.equal(commitDraftOf(key), null);
});
