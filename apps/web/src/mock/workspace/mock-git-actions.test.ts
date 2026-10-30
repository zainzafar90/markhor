import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "../mock-api.ts";
import { chat, code, value } from "./mock-git-actions-support.ts";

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

  assert.match(off.branch ?? "", /^markhor\//);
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
