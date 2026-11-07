import assert from "node:assert/strict";
import { test } from "node:test";

import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";
import { confirmHeld, openReusing, reusableSlot } from "./preview-slot-reuse.ts";

const SLOT: PreviewSlot = {
  slot: 3,
  conversation_id: "c",
  upstream_port: 5173,
  gateway_port: 9003,
  label: "vite",
  state: "running",
};

test("the same server reuses its slot", () => {
  assert.equal(reusableSlot(SLOT, 5173, false), SLOT);
});

test("another port, a stopped slot or a forced fresh open does not reuse", () => {
  assert.equal(reusableSlot(SLOT, 3000, false), null);
  assert.equal(reusableSlot({ ...SLOT, state: "stopped" }, 5173, false), null);
  assert.equal(reusableSlot(SLOT, 5173, true), null);
  assert.equal(reusableSlot(null, 5173, false), null);
});

test("a working reused slot skips the open call", async () => {
  let opened = 0;
  const view = await openReusing({
    held: SLOT,
    port: 5173,
    fresh: false,
    signIn: async () => ({ kind: "open" }),
    openFresh: async () => {
      opened += 1;

      return { kind: "open" };
    },
  });

  assert.equal(view.kind, "open");
  assert.equal(opened, 0);
});

test("a reused slot whose ticket fails opens a fresh slot", async () => {
  let opened = 0;
  const view = await openReusing({
    held: SLOT,
    port: 5173,
    fresh: false,
    signIn: async () => ({ kind: "failed" }),
    openFresh: async () => {
      opened += 1;

      return { kind: "open" };
    },
  });

  assert.equal(view.kind, "open");
  assert.equal(opened, 1);
});

test("a recycled slot number for another port is not confirmed", async () => {
  const recycled = { ...SLOT, upstream_port: 3000, gateway_port: 9003 };

  assert.equal(await confirmHeld(SLOT, async () => [recycled]), null);
  assert.equal(await confirmHeld(SLOT, async () => [{ ...SLOT, gateway_port: 9100 }]), null);
});

test("a listed running slot is confirmed; missing, stopped or unknown is not", async () => {
  assert.deepEqual(await confirmHeld(SLOT, async () => [SLOT]), SLOT);
  assert.equal(await confirmHeld(SLOT, async () => []), null);
  assert.equal(await confirmHeld(SLOT, async () => [{ ...SLOT, state: "stopped" }]), null);
  assert.equal(await confirmHeld(SLOT, async () => null), null);
  assert.equal(await confirmHeld(null, async () => [SLOT]), null);
});
