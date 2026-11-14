import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { groupSlots } from "../tool/tool-groups.ts";
import { summarizeTools } from "../tool/tool-summary.ts";
import { parkedKind, parkedStepOf } from "./parked-step.ts";
import { summarizeSteps } from "./step-summary.ts";

function notice(id: string, text: string): Block {
  return { block_id: id, ordinal: 1, command_id: null, run_id: null, kind: "notice", text };
}

test("a parked line gives its tool name and detail", () => {
  assert.deepEqual(parkedStepOf(notice("wake:c:1", "Used Bash: ls -la")), {
    name: "Bash",
    detail: "ls -la",
  });
  assert.deepEqual(parkedStepOf(notice("wake:c:2", "Used Task")), { name: "Task", detail: null });
});

test("lines that do not match stay ordinary notices", () => {
  assert.equal(parkedStepOf(notice("wake:c:1", "Used a tool somewhere")), null);
  assert.equal(parkedStepOf(notice("wake:c:1", "Waiting")), null);
  assert.equal(parkedStepOf(notice("folder:1", "Used Bash: ls")), null);
  assert.equal(parkedStepOf(undefined), null);
});

test("Bash is a command, Read a read, Edit and Write an edit, the rest a tool", () => {
  assert.deepEqual(["Bash", "Read", "Edit", "Write", "Grep"].map(parkedKind), [
    "command",
    "read",
    "edit",
    "edit",
    "other",
  ]);
});

test("parked lines count from their tool names", () => {
  const lines = ["Used Bash: a", "Used Bash: b", "Used Read: f", "Used Write: g", "Used Grep: x"];
  const blocks = lines.map((text, index) => notice(`wake:c:${index}`, text));

  assert.equal(summarizeTools(blocks), "Ran 2 commands, made 1 edit, read 1 file, used a tool");
  assert.equal(summarizeSteps(blocks).icon, "mixed");
  assert.equal(summarizeSteps(blocks.slice(0, 2)).icon, "command");
});

test("consecutive parked lines fold into one group, even a single one", () => {
  const order = ["wake:c:1", "wake:c:2", "txt:r:0", "wake:c:3"];
  const slots = groupSlots(
    order,
    () => false,
    () => "",
    (id) => id.startsWith("wake:") && id !== "txt:r:0",
  );

  assert.deepEqual(slots.get("wake:c:1"), {
    kind: "head",
    members: ["wake:c:1", "wake:c:2"],
    atEnd: false,
  });
  assert.deepEqual(slots.get("wake:c:3"), { kind: "head", members: ["wake:c:3"], atEnd: true });
});
