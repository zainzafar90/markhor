import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { ApiResult } from "../../api/zenro-api.ts";
import { createMockApi, type MockApi } from "../mock-api.ts";
import { gitExtra } from "./mock-git-status.ts";

function value<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));
  return result.value;
}

function code(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));
  return result.error.error;
}

/* the number and head the ship bar's last refresh showed */
async function pin(api: MockApi, id: string): Promise<{ pr_number: number; head: string }> {
  const { pr } = value(await api.gitRefresh(id));

  assert.ok(pr?.head, "the refresh shows a head");

  return { pr_number: pr.number, head: pr.head };
}

async function chat(api: MockApi, mode: "worktree" | "in_folder"): Promise<string> {
  const project = value(
    await api.createProject({
      project_id: uuidV7(),
      name: `site-${uuidV7()}`,
      default_harness: null,
    }),
  ).project;
  const id = uuidV7();

  value(
    await api.createConversation({
      conversation_id: id,
      title: "Hero",
      cwd: null,
      harness: null,
      project_id: project.project_id,
      mode,
    }),
  );
  api.server.journal.workspace.projects.get(project.project_id)!.remoteUrl =
    "https://github.com/z/site";
  gitExtra(api.server.journal, id).uncommitted = 2;

  return id;
}

test("commit, push and PR each run alone and then say nothing to do", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await chat(api, "worktree");
  const commit = { message: null, files: null, confirmed: false, branch_off: false };

  assert.equal(value(await api.gitAction(id, { action: "commit", body: commit })).done, true);
  assert.equal(value(await api.gitAction(id, { action: "commit", body: commit })).done, false);
  assert.equal(
    code(await api.gitAction(id, { action: "pr", body: { title: null, body: null } })),
    "invalid",
  );

  const push = { confirmed: false, branch_off: false };

  assert.equal(value(await api.gitAction(id, { action: "push", body: push })).done, true);
  assert.equal(value(await api.gitAction(id, { action: "push", body: push })).done, false);

  const opened = value(
    await api.gitAction(id, { action: "pr", body: { title: null, body: null } }),
  );

  assert.equal(opened.done, true);
  assert.equal(
    value(await api.gitAction(id, { action: "pr", body: { title: null, body: null } })).done,
    false,
  );
});

test("the default branch asks first and can branch off", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await chat(api, "in_folder");
  const ask = { message: null, files: null, confirmed: false, branch_off: false };

  assert.equal(code(await api.gitAction(id, { action: "commit", body: ask })), "confirm_required");

  const off = value(
    await api.gitAction(id, { action: "commit", body: { ...ask, branch_off: true } }),
  );

  assert.match(off.branch ?? "", /^zenro\//);
});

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

async function openPr(api: MockApi): Promise<string> {
  const id = await chat(api, "worktree");

  await api.gitAction(id, {
    action: "commit",
    body: { message: null, files: null, confirmed: false, branch_off: false },
  });
  await api.gitAction(id, { action: "push", body: { confirmed: false, branch_off: false } });
  await api.gitAction(id, { action: "pr", body: { title: null, body: null } });

  return id;
}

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

test("a worktree chat cannot switch branches; a project chat can", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const own = await chat(api, "worktree");
  const shared = await chat(api, "in_folder");

  assert.equal(
    code(await api.gitAction(own, { action: "switch", body: { name: "main" } })),
    "unsupported",
  );
  value(await api.gitAction(shared, { action: "branch", body: { name: "feature/x" } }));
  assert.equal(value(await api.gitBranches(shared, "feat")).current, "feature/x");
});

test("progress events are journaled for each phase", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = await chat(api, "worktree");

  await api.gitAction(id, {
    action: "commit",
    body: { message: null, files: null, confirmed: false, branch_off: false },
  });

  const phases = api.server.journal.events.filter((event) => event.type === "git.progress");

  assert.equal(phases.length, 2);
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
