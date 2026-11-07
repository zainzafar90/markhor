import assert from "node:assert/strict";
import { test } from "node:test";

import { markhorRunner } from "./markhor-command.ts";
import { slashItems } from "./slash-items.ts";

function namesFor(planSupported: boolean): string[] {
  return slashItems([], "", true, planSupported).map((item) => item.name);
}

function setup(shown: string): { chosen: string[]; run: ReturnType<typeof markhorRunner> } {
  const chosen: string[] = [];
  const run = markhorRunner({
    openModel: () => chosen.push("model"),
    showStash: () => chosen.push("stash"),
    plan: { shown, choose: (value: string) => chosen.push(`plan:${value}`) },
  });

  return { chosen, run };
}

test("/plan turns plan mode on when it is off and off when it is on", () => {
  const off = setup("off");
  const on = setup("on");

  off.run("plan");
  on.run("plan");

  assert.deepEqual(off.chosen, ["plan:on"]);
  assert.deepEqual(on.chosen, ["plan:off"]);
});

test("the other commands keep their own actions", () => {
  const { chosen, run } = setup("off");

  run("model");
  run("stash");

  assert.deepEqual(chosen, ["model", "stash"]);
});

test("/plan is offered only where the agent has plan mode", () => {
  assert.deepEqual(namesFor(false), ["model", "stash"]);
  assert.deepEqual(namesFor(true), ["model", "stash", "plan"]);
});
