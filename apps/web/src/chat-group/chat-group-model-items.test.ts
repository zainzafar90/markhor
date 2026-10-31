import assert from "node:assert/strict";
import { test } from "node:test";

import type { MenuItem } from "../ui/menu.tsx";
import { compareMenuItems, type CompareControls } from "./chat-group-model-items.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";

function rig(on: boolean, available = true) {
  const calls: string[] = [];
  const added: ChatGroupTarget[] = [];
  const compare: CompareControls = {
    available,
    on,
    start: () => calls.push("start"),
    stop: () => calls.push("stop"),
    add: (target) => {
      calls.push("add");
      added.push(target);
    },
  };
  const items: MenuItem[] = [
    { id: "model:default", label: "Default", run: () => calls.push("choose default") },
    { id: "model:opus", label: "Opus", run: () => calls.push("choose opus") },
    { id: "switch-agent", label: "Switch agent…", run: () => calls.push("switch") },
  ];

  return { calls, added, items: compareMenuItems(items, "claude", compare) };
}

function byId(items: readonly MenuItem[], id: string): MenuItem {
  const found = items.find((item) => item.id === id);

  assert.ok(found, `no item ${id}`);

  return found;
}

test("a plain click on a model leaves compare first, so it returns to one model", () => {
  const { calls, items } = rig(true);

  byId(items, "model:opus").run();

  assert.deepEqual(calls, ["stop", "choose opus"]);
});

test("a shift-click adds that model as a target and does not choose it", () => {
  const { calls, added, items } = rig(false);

  byId(items, "model:opus").shiftRun?.();

  assert.deepEqual(calls, ["add"]);
  assert.deepEqual(added, [{ harness: "claude", model: "opus", effort: null }]);
});

test("a shift-click on Default adds the agent's own default, not a model called default", () => {
  const { added, items } = rig(false);

  byId(items, "model:default").shiftRun?.();

  assert.deepEqual(added, [{ harness: "claude", model: null, effort: null }]);
});

test("the Compare row starts compare when off and stops it when on", () => {
  const off = rig(false);
  const on = rig(true);

  byId(off.items, "compare").run();
  byId(on.items, "compare").run();

  assert.deepEqual(off.calls, ["start"]);
  assert.deepEqual(on.calls, ["stop"]);
});

test("the Compare row is a checkbox that shows whether compare is on", () => {
  const row = byId(rig(true).items, "compare");

  assert.equal(row.checkbox, true);
  assert.equal(row.checked, true);
});

test("rows that are not models keep their own action", () => {
  const { calls, items } = rig(true);

  byId(items, "switch-agent").run();

  assert.deepEqual(calls, ["switch"]);
});

test("once the chat has messages the menu offers no Compare, so history is never split", () => {
  const { items } = rig(false, false);

  assert.equal(
    items.some((item) => item.id === "compare"),
    false,
  );
  assert.equal(byId(items, "model:opus").shiftRun, undefined);
});
