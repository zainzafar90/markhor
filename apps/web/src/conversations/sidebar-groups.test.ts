import assert from "node:assert/strict";
import { test } from "node:test";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { Project } from "../contract/project-contract.ts";
import { nativeControls } from "../controls/agent-controls.ts";
import type { EnvSnapshot } from "./sidebar-chat-rows.ts";
import { sidebarGroups } from "./sidebar-groups.ts";
import { itemChatIds, sidebarItems } from "./sidebar-items.ts";
import { SETTLED_AFTER_MS } from "./sidebar-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

const NOW = Date.parse("2026-10-24T12:00:00Z");
const ago = (ms: number): string => new Date(NOW - ms).toISOString();
const OLD = ago(SETTLED_AFTER_MS + 1);

function project(id: string, lastActive: string): Project {
  return {
    project_id: `00000000-0000-7000-8000-00000000000${id}`,
    name: `p${id}`,
    path: `/home/z/p${id}`,
    default_harness: "claude",
    references: [],
    created_at: lastActive,
    last_active_at: lastActive,
  };
}

function chat(id: string, projectId: string | null, at: string): ConversationSummary {
  return {
    conversation_id: id,
    title: id,
    status: "idle",
    last_activity_at: at,
    queue_paused_reason: null,
    harness: "claude",
    default_model: "default",
    settings_revision: 0,
    ...nativeControls("claude"),
    attention: null,
    project_id: projectId,
    worktree_id: null,
    archived: false,
    output_seq: 0,
    marks: { seen_seq: 0, pinned: false, snooze: null },
  };
}

function env(partial: Partial<EnvSnapshot>): EnvSnapshot {
  return {
    key: "vps",
    label: "vps",
    status: "online",
    projects: [],
    moreProjects: false,
    chats: [],
    worktrees: new Map(),
    ...partial,
  };
}

const NONE = new Map<string, CreationState>();
const OPEN = { collapsed: new Set<string>(), settledOpen: new Set<string>() };

test("projects from every environment merge by recent activity, labelled", () => {
  const a = project("1", ago(5_000));
  const b = project("2", ago(1_000));
  const groups = sidebarGroups(
    [env({ projects: [a] }), env({ key: "mac", label: "mac", projects: [b] })],
    NONE,
    NOW,
    10,
  );

  assert.deepEqual(
    groups.projects.map((group) => [group.envLabel, group.project.name]),
    [
      ["mac", "p2"],
      ["vps", "p1"],
    ],
  );
  assert.equal(sidebarGroups([env({ projects: [a] })], NONE, NOW, 10).projects[0]?.envLabel, null);
});

test("chats land in their project; projectless ones under Chats; quiet ones settle", () => {
  const p = project("1", ago(0));
  const groups = sidebarGroups(
    [
      env({
        projects: [p],
        chats: [
          chat("in", p.project_id, ago(1_000)),
          chat("old", p.project_id, OLD),
          chat("loose", null, ago(2_000)),
          chat("lost", "00000000-0000-7000-8000-0000000000ff", ago(3_000)),
        ],
      }),
    ],
    new Map([
      [
        "new",
        {
          kind: "creating",
          envKey: "vps",
          harness: null,
          projectId: p.project_id,
          mode: "worktree",
        },
      ],
    ]),
    NOW,
    10,
  );
  const group = groups.projects[0];

  assert.deepEqual(
    group?.active.map((row) => row.id),
    ["new", "in"],
  );
  assert.deepEqual(
    group?.settled.map((row) => row.id),
    ["old"],
  );
  assert.deepEqual(
    groups.chats.active.map((row) => row.id),
    ["loose"],
  );
  assert.deepEqual(
    groups.elsewhere.active.map((row) => row.id),
    ["lost"],
  );
});

test("the limit hides idle projects but never busy ones", () => {
  const busy = project("1", ago(9_000));
  const idle = [project("2", ago(1_000)), project("3", ago(2_000))];
  const groups = sidebarGroups(
    [
      env({
        projects: [busy, ...idle],
        chats: [chat("c", busy.project_id, ago(10))],
        moreProjects: true,
      }),
    ],
    NONE,
    NOW,
    1,
  );

  assert.deepEqual(
    groups.projects.map((group) => group.project.name),
    ["p2", "p1"],
  );
  assert.equal(groups.hiddenProjects, 1);
  assert.equal(groups.moreProjects, true);
});

test("an offline environment shows as offline, never as an error", () => {
  const cached = project("1", ago(0));
  const groups = sidebarGroups(
    [
      env({ key: "vps", status: "online" }),
      env({ key: "mac", label: "mac", status: "offline", projects: [cached] }),
      env({ key: "pi", label: "pi", status: "offline", projects: null, chats: null }),
      env({ key: "new", label: "new", status: "connecting", projects: null, chats: null }),
    ],
    NONE,
    NOW,
    10,
  );

  assert.equal(groups.projects[0]?.offline, true);
  assert.deepEqual(
    groups.unreachable.map((each) => each.key),
    ["pi"],
  );
});

test("collapsed projects and closed folds drop out of the shortcut order", () => {
  const p = project("1", ago(0));
  const groups = sidebarGroups(
    [
      env({
        projects: [p],
        chats: [chat("a", p.project_id, ago(1)), chat("b", null, OLD), chat("c", null, ago(2))],
      }),
    ],
    NONE,
    NOW,
    10,
  );
  const key = groups.projects[0]?.key ?? "";

  assert.deepEqual(itemChatIds(sidebarItems(groups, OPEN)), ["a", "c"]);
  assert.deepEqual(
    itemChatIds(
      sidebarItems(groups, { collapsed: new Set([key]), settledOpen: new Set(["chats"]) }),
    ),
    ["c", "b"],
  );
});
