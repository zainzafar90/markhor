import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/markhor-api.ts";
import type { DiffFile } from "../../contract/git/git-contract.ts";
import { createMockApi } from "../mock-api.ts";
import { seedConversation } from "../mock-seed.ts";
import { seedTurnDiffs, textFile } from "./mock-workspace-seed.ts";

function value<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));
  return result.value;
}

function errorOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));
  return result.error.error;
}

const A = textFile("a.ts", { remove: ["x"], add: ["y", "z"] });
const B = textFile("b.ts", { remove: [], add: ["new"] });
const A2: DiffFile = { ...A, additions: 5 };

function setup() {
  const api = createMockApi({ stepDelayMs: 1 });
  const turns = [
    { prompt: "first change", reply: "ok" },
    { prompt: "second change", reply: "ok" },
    { prompt: "third change", reply: "ok" },
  ];
  const chat = seedConversation(api, "Turns", turns);

  seedTurnDiffs(api, chat, [
    { files: [A, B] },
    { files: [A2], state: "dropped" },
    { files: [], headMoved: { from: "a".repeat(40), to: "b".repeat(40) } },
  ]);

  return { api, chat };
}

test("each seeded turn lists its prompt, number and totals", async () => {
  const { api, chat } = setup();
  const list = value(await api.getTurnDiffs(chat)).turns;

  assert.deepEqual(
    list.map((turn) => [turn.number, turn.prompt, turn.state, turn.files]),
    [
      [1, "first change", "ready", 2],
      [2, "second change", "dropped", 1],
      [3, "third change", "ready", 0],
    ],
  );
  assert.equal(list[2]?.head_moved?.to, "b".repeat(40));
});

test("a dropped turn refuses its diff in the server's words", async () => {
  const { api, chat } = setup();
  const list = value(await api.getTurnDiffs(chat)).turns;
  const reply = await api.getTurnDiff(chat, list[1]?.run_id ?? "", { kind: "end" });

  assert.equal(errorOf(reply), "checkpoint_unavailable");
});

test("a range joins the turns, later edits winning, and cannot run backwards", async () => {
  const { api, chat } = setup();
  const [first, , third] = value(await api.getTurnDiffs(chat)).turns;
  const range = value(
    await api.getTurnDiff(chat, first?.run_id ?? "", { kind: "run", run_id: third?.run_id ?? "" }),
  );

  assert.deepEqual(
    range.files.map((file) => file.path),
    ["a.ts", "b.ts"],
  );
  assert.equal(range.files[0]?.additions, 5);

  const backwards = await api.getTurnDiff(chat, third?.run_id ?? "", {
    kind: "run",
    run_id: first?.run_id ?? "",
  });

  assert.equal(errorOf(backwards), "invalid");
});

test("the mock list carries no patches and its patch route returns one file at a time", async () => {
  const { api, chat } = setup();
  const [first] = value(await api.getTurnDiffs(chat)).turns;
  const run = first?.run_id ?? "";
  const list = value(await api.getTurnDiff(chat, run, { kind: "end" }));
  const patch = value(
    await api.getTurnPatch(chat, run, { kind: "end" }, { path: "a.ts", oldPath: null, tree: null }),
  );

  assert.equal("patch" in (list.files[0] ?? {}), false);
  assert.equal(patch.path, "a.ts");
  assert.equal(patch.patch.kind, "text");
});

test("a now patch refuses a tree its list did not name, like the server", async () => {
  const { api, chat } = setup();
  const [, , third] = value(await api.getTurnDiffs(chat)).turns;
  const run = third?.run_id ?? "";
  const now = { kind: "now" } as const;
  const list = value(await api.getTurnDiff(chat, run, now));
  const stale = await api.getTurnPatch(chat, run, now, { path: "a.ts", oldPath: null, tree: "0" });

  assert.equal(errorOf(stale), "not_found");
  assert.match(list.tree, /^[0-9a-f]{40}$/);
});

test("a patch for a file outside the span is not found", async () => {
  const { api, chat } = setup();
  const [first] = value(await api.getTurnDiffs(chat)).turns;
  const missing = await api.getTurnPatch(
    chat,
    first?.run_id ?? "",
    { kind: "end" },
    { path: "nope.ts", oldPath: null, tree: null },
  );

  assert.equal(errorOf(missing), "not_found");
});

test("an unknown turn is not found", async () => {
  const { api, chat } = setup();

  assert.equal(errorOf(await api.getTurnDiff(chat, "nope", { kind: "end" })), "not_found");
});
