import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../contract/run/block-contract.ts";
import type { SwitchKind } from "../contract/transfer/handoff-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import {
  dividerMatches,
  newestDivider,
  settledChip,
  type PendingTarget,
} from "./handoff-chip-settled.ts";
import type { ChipView } from "./handoff-chip-view.ts";

function divider(id: string, agent: Harness, kind: SwitchKind = "switched"): Block {
  return {
    block_id: id,
    ordinal: 1,
    command_id: null,
    run_id: null,
    kind: "agent_switch",
    agent,
    model: "m",
    switch_kind: kind,
    brief_tokens: null,
    brief_blob_id: null,
  };
}

function note(id: string): Block {
  return { block_id: id, ordinal: 2, command_id: null, run_id: null, kind: "notice", text: "x" };
}

function lookup(blocks: readonly Block[]): (id: string) => Block | undefined {
  return (id) => blocks.find((block) => block.block_id === id);
}

function target(harness: Harness, kind: SwitchKind): PendingTarget {
  return { harness, kind };
}

const BRIEF: ChipView = { kind: "brief", label: "Switching to Codex", text: "t", omitted: 0 };
const REFUSED: ChipView = { kind: "refused", label: "x", refusal: "no" };

test("the newest live divider is found past later blocks", () => {
  const blocks = [divider("d1", "claude"), divider("d2", "codex"), note("n")];
  const found = newestDivider(["d1", "d2", "n"], lookup(blocks));

  assert.equal(found?.block_id, "d2");
});

test("a later block does not bring the cleared note back", () => {
  const blocks = [divider("d", "codex"), note("n")];
  const found = newestDivider(["d", "n"], lookup(blocks));

  assert.equal(dividerMatches(found, target("codex", "switched")), true);
});

test("an older divider does not clear a newer pending switch", () => {
  const blocks = [divider("old", "codex")];
  const found = newestDivider(["old"], lookup(blocks));

  assert.equal(dividerMatches(found, target("claude", "switched")), false);
  assert.equal(dividerMatches(found, target("codex", "fresh")), false);
});

test("a chat with no divider or no pending switch shows its note", () => {
  assert.equal(dividerMatches(null, target("codex", "switched")), false);
  assert.equal(dividerMatches({ agent: "codex", switch_kind: "switched" }, null), false);
});

test("a settled switch clears the brief note but keeps a refusal", () => {
  assert.equal(settledChip(BRIEF, true), null);
  assert.equal(settledChip(BRIEF, false), BRIEF);
  assert.equal(settledChip(REFUSED, true), REFUSED);
  assert.equal(settledChip(null, true), null);
});
