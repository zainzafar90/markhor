import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { createAppSession } from "../app/app-session.ts";
import { readWorktreeList } from "../contract/git/worktree-contract.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { manualClock, memoryStorage } from "../send/send-test-kit.ts";
import { worktreesQuery } from "./use-worktrees.ts";

function queryOptions() {
  const session = createAppSession({
    environment: { key: "paired", label: "Paired", current: false },
    api: createMockApi({ stepDelayMs: 1 }),
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged() {},
    onUnauthorized() {},
  });

  return worktreesQuery(session, "project");
}

function worktreeList() {
  return readWorktreeList(
    JSON.parse(
      readFileSync(
        new URL("../../../../crates/contract/fixtures/worktree-list-sized.json", import.meta.url),
        "utf8",
      ),
    ),
  );
}

test("worktree queries poll while background status counts are unknown", () => {
  const options = queryOptions();
  const data = worktreeList();

  assert.equal(typeof options.refetchInterval, "function");

  data.worktrees[0]!.uncommitted = null;
  assert.equal(options.refetchInterval({ state: { data, status: "success" } }), 1_000);
  data.worktrees[0]!.uncommitted = 0;
  data.worktrees[0]!.unpushed = null;
  assert.equal(options.refetchInterval({ state: { data, status: "success" } }), 1_000);
});

test("worktree queries keep refreshing complete status for external edits", () => {
  const options = queryOptions();
  const data = worktreeList();

  assert.equal(typeof options.refetchInterval, "function");

  data.worktrees[0]!.uncommitted = 0;
  data.worktrees[0]!.unpushed = 0;
  assert.equal(options.refetchInterval({ state: { data, status: "success" } }), 5_000);
  assert.equal(
    options.refetchInterval({ state: { data: { ...data, worktrees: [] }, status: "success" } }),
    5_000,
  );
});

test("failed worktree refreshes use the slower interval with cached unknown counts", () => {
  const options = queryOptions();
  const data = worktreeList();

  assert.equal(typeof options.refetchInterval, "function");

  data.worktrees[0]!.uncommitted = null;
  assert.equal(options.refetchInterval({ state: { data, status: "error" } }), 5_000);
});
