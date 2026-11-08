import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { ConversationMarks } from "../contract/conversation/conversation-marks-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { rowMeta, summaryRows, type EnvSnapshot } from "./sidebar-chat-rows.ts";
import { sidebarGroups } from "./sidebar-groups.ts";
import { itemChatIds, sidebarItems } from "./sidebar-items.ts";
import { SETTLED_AFTER_MS } from "./sidebar-rows.ts";

const NOW = Date.parse("2026-10-25T12:00:00Z");
const OLD = new Date(NOW - SETTLED_AFTER_MS - 1).toISOString();
const PROJECT = "00000000-0000-7000-8000-000000000001";
const WORKTREE = "00000000-0000-7000-8000-0000000000aa";
const UNMARKED: ConversationMarks = { seen_seq: 0, pinned: false, snooze: null };

function chat(id: string, patch: Partial<ConversationSummary> = {}): ConversationSummary {
  return {
    conversation_id: id,
    title: id,
    status: "idle",
    last_activity_at: new Date(NOW - 1_000).toISOString(),
    queue_paused_reason: null,
    harness: "codex",
    default_model: "default",
    settings_revision: 0,
    permission_mode: "auto_accept_edits",
    plan: "off",
    effort: "default",
    attention: null,
    project_id: PROJECT,
    worktree_id: null,
    archived: false,
    output_seq: 0,
    marks: UNMARKED,
    ...patch,
  };
}

const project: Project = {
  project_id: PROJECT,
  name: "markhor",
  path: "/home/z/markhor",
  default_harness: "claude",
  references: [],
  created_at: OLD,
  last_active_at: OLD,
};

function env(chats: ConversationSummary[], worktrees: WorktreeStatus[] = []): EnvSnapshot {
  return {
    key: "vps",
    label: "vps",
    status: "online",
    projects: [project],
    moreProjects: false,
    chats,
    worktrees: new Map(worktrees.map((each) => [each.worktree_id, each])),
  };
}

function worktree(pr: number | null): WorktreeStatus {
  return {
    worktree_id: WORKTREE,
    project_id: PROJECT,
    conversation_id: "w",
    kind: "folder",
    path: "/home/z/markhor/.markhor-worktrees/w",
    branch: "markhor/fix-queue",
    base_branch: "main",
    base_commit: "abc",
    state: "active",
    pr_url: null,
    pr_number: pr,
    created_at: OLD,
    uncommitted: 0,
    unpushed: 0,
    size_bytes: null,
  };
}

const NO_FOLDS = { collapsed: new Set<string>(), settledOpen: new Set<string>() };

test("pinned chats lead in their own group and leave their project", () => {
  const pinned = chat("pinned", { marks: { ...UNMARKED, pinned: true }, last_activity_at: OLD });
  const groups = sidebarGroups([env([chat("plain"), pinned])], new Map(), NOW, 10);

  assert.deepEqual(
    groups.pinned.active.map((row) => row.id),
    ["pinned"],
  );
  assert.deepEqual(
    groups.projects[0]?.active.map((row) => row.id),
    ["plain"],
  );
  assert.deepEqual(itemChatIds(sidebarItems(groups, NO_FOLDS)), ["pinned", "plain"]);
});

test("a snoozed chat folds away until newer output wakes it", () => {
  const snooze = { after_seq: 5, until: null };
  const asleep = chat("asleep", { output_seq: 5, marks: { ...UNMARKED, seen_seq: 5, snooze } });
  const woken = chat("woken", { output_seq: 6, marks: { ...UNMARKED, seen_seq: 5, snooze } });
  const group = sidebarGroups([env([asleep, woken])], new Map(), NOW, 10).projects[0];

  assert.deepEqual(
    group?.snoozed.map((row) => row.id),
    ["asleep"],
  );
  assert.deepEqual(
    group?.active.map((row) => row.id),
    ["woken"],
  );
});

test("a snoozed chat in an unloaded project stays folded, not in Elsewhere", () => {
  const snooze = { after_seq: 5, until: null };
  const asleep = chat("asleep", { output_seq: 5, marks: { ...UNMARKED, seen_seq: 5, snooze } });
  const woken = chat("woken", { output_seq: 6, marks: { ...UNMARKED, seen_seq: 5, snooze } });
  const groups = sidebarGroups([{ ...env([asleep, woken]), projects: [] }], new Map(), NOW, 10);

  assert.deepEqual(itemChatIds(sidebarItems(groups, NO_FOLDS)), ["woken"]);
});

test("an unread chat stays out of Settled however old it is", () => {
  const unread = chat("unread", { last_activity_at: OLD, output_seq: 3 });
  const read = chat("read", {
    last_activity_at: OLD,
    output_seq: 3,
    marks: { ...UNMARKED, seen_seq: 3 },
  });
  const group = sidebarGroups([env([unread, read])], new Map(), NOW, 10).projects[0];

  assert.deepEqual(
    group?.active.map((row) => row.id),
    ["unread"],
  );
  assert.deepEqual(
    group?.settled.map((row) => row.id),
    ["read"],
  );
});

test("the second line names the project outside its group, the agent, and the PR over the branch", () => {
  const branch = summaryRows(env([chat("w", { worktree_id: WORKTREE })], [worktree(null)]), NOW);
  const pr = summaryRows(env([chat("w", { worktree_id: WORKTREE })], [worktree(42)]), NOW);
  const [row] = branch;
  const [withPr] = pr;

  assert.ok(row && withPr);
  assert.deepEqual(rowMeta(row, true), ["markhor", "Codex", "markhor/fix-queue"]);
  assert.deepEqual(rowMeta(row, false), ["Codex", "markhor/fix-queue"]);
  assert.deepEqual(rowMeta(withPr, false), ["Codex", "#42"]);
  assert.deepEqual(rowMeta({ ...row, branch: "markhor/836637c2e1" }, false), ["Codex"]);
});

test("an ACP chat row names the agent by its label, falling back to the id", () => {
  const [row] = summaryRows(env([chat("a", { harness: "acp", acp_agent: "gemini" })]), NOW);

  assert.ok(row);
  assert.deepEqual(rowMeta(row, false, [{ id: "gemini", label: "Gemini CLI" }]), ["Gemini CLI"]);
  assert.deepEqual(rowMeta(row, false), ["gemini"]);
});
