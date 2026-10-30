import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/markhor-api.ts";
import { createMockApi } from "../mock-api.ts";
import { addMockDir } from "./mock-workspace-state.ts";

function value<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));
  return result.value;
}

function errorOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));
  return result.error.error;
}

test("browse pages one folder, sorted without case, skipping dot names", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const { workspace } = api.server.journal;

  for (let index = 0; index < 450; index += 1) {
    addMockDir(workspace, `big/d${String(index).padStart(3, "0")}`, index % 2 === 0);
  }

  addMockDir(workspace, "big/.cache", false);
  addMockDir(workspace, "big/Alpha", true);

  const first = value(await api.browse({ path: "big", q: "", cursor: null }));
  assert.equal(first.entries.length, 200);
  assert.equal(first.entries[0]?.name, "Alpha");
  assert.equal(first.entries[0]?.is_git_repo, true);
  assert.equal(first.home, workspace.home);

  const second = value(await api.browse({ path: "big", q: "", cursor: first.next_cursor }));
  const third = value(await api.browse({ path: "big", q: "", cursor: second.next_cursor }));
  assert.equal(third.entries.length, 51);
  assert.equal(third.next_cursor, null);
  assert.ok(![...first.entries, ...third.entries].some((entry) => entry.name.startsWith(".")));

  assert.equal(value(await api.browse({ path: "big", q: "D44", cursor: null })).entries.length, 10);
});

test("browse refuses absolute paths, .. and missing folders", async () => {
  const api = createMockApi({ stepDelayMs: 1 });

  assert.equal(errorOf(await api.browse({ path: "/etc", q: "", cursor: null })), "invalid");
  assert.equal(errorOf(await api.browse({ path: "a/../b", q: "", cursor: null })), "invalid");
  assert.equal(errorOf(await api.browse({ path: "nope", q: "", cursor: null })), "path_not_found");
  assert.equal(value(await api.browse({ path: "", q: "", cursor: null })).path, "");
});
