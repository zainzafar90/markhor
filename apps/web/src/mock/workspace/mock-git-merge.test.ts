import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../mock-api.ts";
import { chat, code, openPr, pin, value } from "./mock-git-actions-support.ts";
import { gitExtra } from "./mock-git-status.ts";

test("merge asks on failing checks, then marks the worktree merged", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await chat(api, "worktree");

  await api.gitAction(id, {
    action: "commit",
    body: { message: null, files: null, confirmed: false, branch_off: false },
  });
  await api.gitAction(id, { action: "push", body: { confirmed: false, branch_off: false } });
  await api.gitAction(id, { action: "pr", body: { title: null, body: null } });
  gitExtra(api.server.journal, id).checks = "failing";

  assert.equal(
    code(
      await api.gitAction(id, {
        action: "merge",
        body: { confirmed: false, method: null, ...(await pin(api, id)) },
      }),
    ),
    "confirm_required",
  );
  value(
    await api.gitAction(id, {
      action: "merge",
      body: { confirmed: true, method: null, ...(await pin(api, id)) },
    }),
  );

  const worktree = [...api.server.journal.workspace.worktrees.values()].find(
    (w) => w.conversation_id === id,
  );

  assert.equal(worktree?.state, "merged");
});

test("the merge menu lists the allowed methods and defaults to the last one used", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await openPr(api);

  assert.deepEqual(value(await api.gitMergeOptions(id)), {
    allowed: ["squash", "rebase"],
    default: "squash",
  });
  value(
    await api.gitAction(id, {
      action: "merge",
      body: { confirmed: false, method: "rebase", ...(await pin(api, id)) },
    }),
  );
  assert.equal(value(await api.gitMergeOptions(id)).default, "rebase");
});

test("a merge method the repo does not allow is refused", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await openPr(api);

  assert.equal(
    code(
      await api.gitAction(id, {
        action: "merge",
        body: { confirmed: false, method: "merge", ...(await pin(api, id)) },
      }),
    ),
    "invalid",
  );
});

test("merge refuses a PR number other than the one the user saw", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await openPr(api);
  const seen = await pin(api, id);
  const body = { confirmed: false, method: null, ...seen, pr_number: seen.pr_number + 1 };

  assert.equal(code(await api.gitAction(id, { action: "merge", body })), "pr_not_found");
});

test("merge refuses a head that moved after the user saw it", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await openPr(api);
  const seen = await pin(api, id);

  gitExtra(api.server.journal, id).head = "b".repeat(40);

  const body = { confirmed: false, method: null, ...seen };

  assert.equal(code(await api.gitAction(id, { action: "merge", body })), "pr_head_moved");
});
