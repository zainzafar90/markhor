import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import { syncActions } from "./sync-actions.ts";

function status(patch: Partial<GitStatusReply> = {}): GitStatusReply {
  return {
    environment_id: "e",
    conversation_id: "c",
    folder: "/f",
    branch: "work",
    base_branch: "main",
    default_branch: "main",
    detached: false,
    no_commits: false,
    remote: "origin",
    upstream: "origin/work",
    ahead: 0,
    behind: 0,
    uncommitted: 0,
    unpushed: 0,
    files: [],
    files_truncated: false,
    pr: null,
    pr_unavailable: null,
    fetch: "done",
    ...patch,
  };
}

function reasons(patch: Partial<GitStatusReply>): Record<string, string | null> {
  return Object.fromEntries(syncActions(status(patch)).map((each) => [each.id, each.reason]));
}

test("a tracking branch can fetch and pull", () => {
  assert.deepEqual(reasons({}), { fetch: null, pull: null });
});

test("no remote means no sync actions", () => {
  assert.deepEqual(syncActions(status({ remote: null })), []);
});

test("pull needs an upstream and a fast-forward", () => {
  assert.match(reasons({ upstream: null }).pull ?? "", /no upstream/i);
  assert.match(reasons({ ahead: 1, behind: 1 }).pull ?? "", /fast-forwards/);
  assert.equal(reasons({ ahead: 1, behind: 0 }).pull, null);
});

test("a detached head blocks both", () => {
  const found = reasons({ detached: true });

  assert.ok(found.fetch !== null && found.pull !== null);
});
