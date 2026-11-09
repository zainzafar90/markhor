import assert from "node:assert/strict";
import { test } from "node:test";

import { worktreeBadge } from "./worktree-badge.ts";

const NOW = Date.parse("2026-10-29T12:00:00Z");

const clean = {
  state: "active" as const,
  uncommitted: 0,
  unpushed: 0,
  created_at: "2026-09-01T00:00:00Z",
};

test("merged wins over age", () => {
  assert.equal(worktreeBadge({ ...clean, state: "merged" }, null, NOW, 14)?.kind, "merged");
});

test("recent activity gives no badge", () => {
  assert.equal(worktreeBadge(clean, "2026-10-28T00:00:00Z", NOW, 14), null);
});

test("old and clean is stale, old with work is idle", () => {
  assert.equal(worktreeBadge(clean, "2026-10-01T00:00:00Z", NOW, 14)?.kind, "stale");
  assert.equal(worktreeBadge({ ...clean, uncommitted: 2 }, null, NOW, 14)?.kind, "idle");
});

test("a recent file change keeps an old chat from going stale", () => {
  const edited = { ...clean, last_file_change: "2026-10-28T00:00:00Z" };

  assert.equal(worktreeBadge(edited, "2026-10-01T00:00:00Z", NOW, 14), null);
  assert.equal(worktreeBadge(clean, "2026-10-01T00:00:00Z", NOW, 14)?.kind, "stale");
});

test("unknown counts are never called stale", () => {
  assert.equal(worktreeBadge({ ...clean, unpushed: null }, null, NOW, 14)?.kind, "idle");
});
