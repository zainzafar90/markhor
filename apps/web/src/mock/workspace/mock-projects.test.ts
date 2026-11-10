import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { createMockApi } from "../mock-api.ts";
import { addMockDir } from "./mock-workspace-state.ts";

function value<T>(result: ApiResult<T>): T {
  assert.equal(result.kind, "ok", JSON.stringify(result));
  assert.ok(result.kind === "ok");
  return result.value;
}

function errorOf(result: ApiResult<unknown>): string {
  assert.equal(result.kind, "rejected", JSON.stringify(result));
  assert.ok(result.kind === "rejected");
  return result.error.error;
}

test("create replays by id, conflicts on a new body, refuses taken folders", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = uuidV7();
  const body = { project_id: id, name: "site", default_harness: null };

  const first = await api.createProject(body);
  assert.equal(first.kind === "ok" && first.status, 201);
  assert.equal(value(await api.createProject(body)).replayed, true);
  assert.equal(errorOf(await api.createProject({ ...body, name: "other" })), "project_id_conflict");
  assert.equal(errorOf(await api.createProject({ ...body, project_id: uuidV7() })), "path_exists");
  assert.equal(
    errorOf(await api.createProject({ ...body, project_id: uuidV7(), name: ".x" })),
    "invalid",
  );
});

test("the list is paged by recent activity and searched by name", async () => {
  const api = createMockApi({ stepDelayMs: 1 });

  for (let index = 0; index < 120; index += 1) {
    value(
      await api.createProject({ project_id: uuidV7(), name: `p${index}`, default_harness: null }),
    );
  }

  const first = value(await api.listProjects({ q: "", cursor: null }));
  assert.equal(first.projects.length, 50);
  assert.ok(first.next_cursor);

  const second = value(await api.listProjects({ q: "", cursor: first.next_cursor }));
  const third = value(await api.listProjects({ q: "", cursor: second.next_cursor }));
  assert.equal(third.projects.length, 20);
  assert.equal(third.next_cursor, null);
  assert.equal(
    new Set([...first.projects, ...second.projects, ...third.projects].map((p) => p.project_id))
      .size,
    120,
  );

  assert.equal(value(await api.listProjects({ q: "P11", cursor: null })).projects.length, 11);
  assert.equal(errorOf(await api.listProjects({ q: "", cursor: "nope" })), "invalid");
});

test("open checks home, existence and reuse; remove refuses while chats remain", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const { workspace } = api.server.journal;
  addMockDir(workspace, "code/app", true);

  const open = (path: string) =>
    api.openProject({ project_id: uuidV7(), path, name: null, default_harness: null });

  assert.equal(errorOf(await open("/etc")), "path_outside_home");
  assert.equal(errorOf(await open(`${workspace.home}/code/missing`)), "path_not_found");

  const project = value(await open(`${workspace.home}/code/app`)).project;
  assert.equal(project.name, "app");
  assert.equal(errorOf(await open(`${workspace.home}/code/app`)), "project_exists");

  const chat = uuidV7();
  value(
    await api.createConversation({
      conversation_id: chat,
      title: null,
      cwd: null,
      harness: null,
      project_id: project.project_id,
      mode: "worktree",
    }),
  );
  assert.equal(errorOf(await api.removeProject(project.project_id)), "project_not_empty");

  value(await api.archiveConversation(chat, { remove_worktree: false }));
  assert.equal(errorOf(await api.removeProject(project.project_id)), "project_not_empty");
});

test("update replaces references, validates them and replays no-ops", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const { workspace } = api.server.journal;
  addMockDir(workspace, "samples/cards", false);

  const project = value(
    await api.createProject({ project_id: uuidV7(), name: "app", default_harness: null }),
  ).project;
  const update = (references: { path: string; hint: string | null }[]) =>
    api.updateProject(project.project_id, { name: null, default_harness: null, references });

  const reference = { path: `${workspace.home}/samples/cards`, hint: "cards in src" };
  assert.equal(value(await update([reference])).project.references.length, 1);
  assert.equal(value(await update([reference])).replayed, true);
  assert.equal(errorOf(await update([{ path: project.path, hint: null }])), "invalid");
  assert.equal(errorOf(await update([{ path: "/tmp", hint: null }])), "path_outside_home");
  assert.equal(errorOf(await update([reference, reference])), "invalid");
});

test("update stores chat defaults and null clears them", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = uuidV7();
  const account = uuidV7();

  value(await api.createProject({ project_id: id, name: "site", default_harness: null }));

  const set = value(
    await api.updateProject(id, {
      name: null,
      default_harness: null,
      references: null,
      default_acp_agent: "hermes",
      default_account_id: account,
    }),
  );
  assert.equal(set.project.default_acp_agent, "hermes");
  assert.equal(set.project.default_account_id, account);

  const cleared = value(
    await api.updateProject(id, {
      name: null,
      default_harness: null,
      references: null,
      default_account_id: null,
    }),
  );
  assert.equal(cleared.project.default_account_id, undefined);
  assert.equal(cleared.project.default_acp_agent, "hermes");
});

const clone = (parent_path: string | null) => ({
  project_id: uuidV7(),
  url: "https://github.com/zain/repo.git",
  name: null,
  default_harness: null,
  parent_path,
});

test("clone goes into a chosen parent folder, which must be a folder inside home", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const parent = value(
    await api.createProject({ project_id: uuidV7(), name: "host", default_harness: null }),
  ).project;

  assert.equal(
    value(await api.cloneProject(clone(parent.path))).project.path,
    `${parent.path}/repo`,
  );
  assert.equal(errorOf(await api.cloneProject(clone("/etc"))), "path_outside_home");
  assert.equal(errorOf(await api.cloneProject(clone(`${parent.path}/nope`))), "path_not_found");
});
