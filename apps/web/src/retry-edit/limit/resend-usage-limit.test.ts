import assert from "node:assert/strict";
import { test } from "node:test";

import type { Block } from "../../contract/run/block-contract.ts";
import { failedRunOfTurn } from "./resend-usage-limit.ts";

const OFFER = { run_id: "r1", resets_at: "2026-10-27T14:20:00Z" };
const USER = { kind: "user_text", command_id: "c1", status: "failed", run_id: null } as Block & {
  kind: "user_text";
};

function lookup(commandId: string) {
  return (id: string): Block | undefined =>
    id === "run:r1" ? ({ kind: "run_status", command_id: commandId } as Block) : undefined;
}

test("the failed run is the offered one when its status block belongs to this turn", () => {
  assert.equal(failedRunOfTurn(USER, OFFER, lookup("c1")), "r1");
});

test("another turn's run, a missing run or no offer names no run", () => {
  assert.equal(failedRunOfTurn(USER, OFFER, lookup("c2")), null);
  assert.equal(
    failedRunOfTurn(USER, OFFER, () => undefined),
    null,
  );
  assert.equal(failedRunOfTurn(USER, null, lookup("c1")), null);
  assert.equal(
    failedRunOfTurn({ ...USER, status: "completed" } as typeof USER, OFFER, lookup("c1")),
    null,
  );
});
