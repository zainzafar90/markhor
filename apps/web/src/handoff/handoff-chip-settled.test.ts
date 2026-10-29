import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/block-contract.ts";
import { endsWithSwitch, settledChip } from "./handoff-chip-settled.ts";
import type { ChipView } from "./handoff-chip-view.ts";

function blocks(kinds: Record<string, string>): (id: string) => Block | undefined {
  return (id) => {
    const kind = kinds[id];

    return kind === undefined ? undefined : ({ kind } as unknown as Block);
  };
}

const BRIEF: ChipView = { kind: "brief", label: "Switching to Codex", text: "t", omitted: 0 };
const REFUSED: ChipView = { kind: "refused", label: "x", refusal: "no" };

test("the divider counts once the switch is the newest block", () => {
  const get = blocks({ a: "user", b: "agent_switch" });

  assert.equal(endsWithSwitch(["a", "b"], get), true);
  assert.equal(endsWithSwitch(["b", "a"], get), false);
  assert.equal(endsWithSwitch([], get), false);
});

test("a settled switch clears the brief note but keeps a refusal", () => {
  assert.equal(settledChip(BRIEF, true), null);
  assert.equal(settledChip(BRIEF, false), BRIEF);
  assert.equal(settledChip(REFUSED, true), REFUSED);
  assert.equal(settledChip(null, true), null);
});
