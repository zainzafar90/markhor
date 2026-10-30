import assert from "node:assert/strict";

import { uuidV7 } from "../../api/uuid-v7.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import type { MockApi } from "../mock-api.ts";
import { gitExtra } from "./mock-git-status.ts";

export function value<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));
  return result.value;
}

export function code(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));
  return result.error.error;
}

/* the pin the last refresh showed */
export async function pin(api: MockApi, id: string): Promise<{ pr_number: number; head: string }> {
  const { pr } = value(await api.gitRefresh(id));

  assert.ok(pr?.head, "the refresh shows a head");

  return { pr_number: pr.number, head: pr.head };
}

export async function chat(api: MockApi, mode: "worktree" | "in_folder"): Promise<string> {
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

export async function openPr(api: MockApi): Promise<string> {
  const id = await chat(api, "worktree");

  await api.gitAction(id, {
    action: "commit",
    body: { message: null, files: null, confirmed: false, branch_off: false },
  });
  await api.gitAction(id, { action: "push", body: { confirmed: false, branch_off: false } });
  await api.gitAction(id, { action: "pr", body: { title: null, body: null } });

  return id;
}
