import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readBlock } from "../contract/run/block-contract.ts";
import type { PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import type { HandoffFacts } from "../contract/transfer/handoff-event-contract.ts";
import { chipView } from "./handoff-chip-view.ts";
import { dividerText } from "./handoff-divider-text.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);

function movedFacts(): HandoffFacts {
  const block = readBlock(
    JSON.parse(readFileSync(new URL("block-agent-switch-moved.json", FIXTURES), "utf8")),
    "block",
  );

  assert.ok(block.kind === "agent_switch");

  return block;
}

test("the server's moved divider reads from the machine, with the session left behind", () => {
  assert.deepEqual(dividerText(movedFacts(), []), {
    title: "Moved from vps · native session not carried",
    brief: {
      label: "brief 9.8k tokens",
      blobId: "01920000-0000-7000-8000-00000000d102",
    },
    note: null,
  });
});

test("a moved divider without a brief leaves the brief parts out", () => {
  const text = dividerText({ ...movedFacts(), brief_tokens: null, brief_blob_id: null }, []);

  assert.equal(text.title, "Moved from vps · native session not carried");
  assert.equal(text.brief, null);
});

test("a moved divider with no machine name still says it moved", () => {
  const { moved_from: _name, ...facts } = movedFacts();

  assert.equal(
    dividerText(facts, []).title,
    "Moved from another machine · native session not carried",
  );
});

test("the composer chip on a moved chat names where it came from", () => {
  const pending: PendingSwitch = {
    from: { harness: "claude", model: "opus" },
    from_controls: { permission_mode: "auto", plan: "on", effort: "high" },
    kind: "moved",
    resumes: false,
    moved_from: "vps",
  };
  const view = chipView({
    target: { harness: "claude", model: "opus" },
    pending,
    preview: { kind: "loading" },
    acpAgents: [],
  });

  assert.equal(view.label, "Moved from vps, continuing on Claude · reading the brief…");
});
