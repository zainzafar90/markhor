import assert from "node:assert/strict";
import { test } from "node:test";

import { firstChatIds, projectsKnown, projectsOf, type EnvFacts } from "./onboarding-index.ts";

function env(key: string, patch: Partial<EnvFacts> = {}): EnvFacts {
  return { key, label: key.toUpperCase(), projects: null, chats: null, ...patch };
}

test("projects from every machine are listed with where they live", () => {
  const envs = [
    env("vps", { projects: [{ project_id: "p1", name: "markhor" }] }),
    env("mac", { projects: [{ project_id: "p2", name: "site" }] }),
    env("down"),
  ];

  assert.deepEqual(projectsOf(envs), [
    { envKey: "vps", envLabel: "VPS", projectId: "p1", name: "markhor" },
    { envKey: "mac", envLabel: "MAC", projectId: "p2", name: "site" },
  ]);
});

test("a machine whose projects are not loaded adds none, rather than an empty entry", () => {
  assert.deepEqual(projectsOf([env("vps")]), []);
});

test("projects are known only once every machine has answered", () => {
  assert.equal(projectsKnown([env("vps", { projects: [] }), env("mac", { projects: [] })]), true);
  assert.equal(projectsKnown([env("vps", { projects: [] }), env("down")]), false);
});

test("each machine's first chat is kept, so Sign in can open a terminal there", () => {
  const envs = [
    env("vps", { chats: [{ conversation_id: "c1" }, { conversation_id: "c2" }] }),
    env("mac", { chats: [] }),
    env("down"),
  ];

  assert.deepEqual([...firstChatIds(envs)], [["vps", "c1"]]);
});
