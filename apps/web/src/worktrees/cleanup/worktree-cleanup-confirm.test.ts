import assert from "node:assert/strict";
import { test } from "node:test";

import {
  readCleanupRequest,
  readCleanupReport,
} from "../../contract/git/worktree-cleanup-contract.ts";

const ID = "018f0000-0000-7000-8000-000000000001";

test("cleanup confirmation preserves the exact previewed IDs, including none", () => {
  assert.deepEqual(readCleanupRequest({ dry_run: false, ids: [ID] }), {
    dry_run: false,
    ids: [ID],
  });
  assert.deepEqual(readCleanupRequest({ dry_run: false, ids: [] }), {
    dry_run: false,
    ids: [],
  });
});

test("cleanup confirmation rejects malformed IDs", () => {
  assert.throws(() => readCleanupRequest({ dry_run: false, ids: ["bad"] }), /UUID/);
});

test("cleanup reports explain IDs skipped after confirmation", () => {
  const report = {
    environment_id: ID,
    dry_run: false,
    removed: [],
    kept: [],
    skipped: [{ worktree_id: ID, reason: "Worktree is busy" }],
  };

  assert.deepEqual(readCleanupReport(report), report);
});
