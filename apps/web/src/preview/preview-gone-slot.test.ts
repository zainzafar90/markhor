import assert from "node:assert/strict";
import { test } from "node:test";

import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";
import { goneSlot } from "./preview-gone-slot.ts";

const SLOT: PreviewSlot = {
  slot: 0,
  conversation_id: "c",
  upstream_port: 5173,
  gateway_port: 9000,
  label: "vite",
  state: "running",
};
const view = { kind: "open", slot: SLOT, shown: 1 };

test("the same slot number on another port counts as gone", () => {
  assert.equal(goneSlot([{ ...SLOT, upstream_port: 3000 }], 5, view), SLOT);
});

test("a matching running slot is not gone; a stopped one is", () => {
  assert.equal(goneSlot([SLOT], 5, view), null);
  assert.equal(goneSlot([{ ...SLOT, state: "stopped" }], 5, view)?.state, "stopped");
});

test("a scan older than the open is ignored", () => {
  assert.equal(goneSlot([], 1, view), null);
});
