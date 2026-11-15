import assert from "node:assert/strict";
import { test } from "node:test";

import { ago, chat, env, NONE, NOW, OLD, OPEN, project } from "./sidebar-groups-fixture.ts";
import { sidebarGroups } from "./sidebar-groups.ts";
import { itemChatIds, sidebarItems } from "./sidebar-items.ts";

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

test("chats land in their project; projectless ones under Chats; quiet ones shelve", () => {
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
    group?.shelved.map((row) => row.id),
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

test("chats of limit-hidden projects stay reachable as hidden rows", () => {
  const shown = project("1", ago(1_000));
  const hidden = project("2", ago(2_000));
  const groups = sidebarGroups(
    [
      env({
        projects: [shown, hidden],
        chats: [chat("old", hidden.project_id, OLD), chat("in", shown.project_id, ago(10))],
      }),
    ],
    NONE,
    NOW,
    1,
  );

  assert.deepEqual(
    groups.projects.map((group) => group.project.name),
    ["p1"],
  );
  assert.deepEqual(
    groups.hiddenRows.map((row) => row.id),
    ["old"],
  );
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
      sidebarItems(groups, { collapsed: new Set([key]), shelvedOpen: new Set(["chats"]) }),
    ),
    ["c", "b"],
  );
});

test("a pinned project outside the limit still shows", () => {
  const [first, second] = [project("1", ago(0)), project("2", ago(9_000))];
  const groups = sidebarGroups([env({ projects: [first, second] })], NONE, NOW, 1, undefined, [
    `vps:${second.project_id}`,
  ]);

  assert.equal(groups.projects.length, 2);
  assert.equal(groups.hiddenProjects, 0);
});
