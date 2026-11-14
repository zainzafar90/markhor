import assert from "node:assert/strict";
import { test } from "node:test";

import { COMMAND_STATUSES } from "../../contract/run/command-contract.ts";
import { waitingKind } from "./waiting-phase.ts";

test("an unaccepted send shows queued", () => {
  assert.equal(waitingKind("sending", "pending"), "queued");
});

test("a dispatching or running turn shows the status line", () => {
  assert.equal(waitingKind("dispatching", "pending"), "working");
  assert.equal(waitingKind("running", "pending"), "working");
  assert.equal(waitingKind("running", "started"), "working");
});

test("an ended run shows nothing, whatever the command says", () => {
  for (const command of ["sending", ...COMMAND_STATUSES] as const) {
    assert.equal(waitingKind(command, "ended"), "none");
  }
});

test("server-queued, finished and steer states stay with their own rows", () => {
  const owned = COMMAND_STATUSES.filter((s) => s !== "dispatching" && s !== "running");

  for (const status of owned) {
    assert.equal(waitingKind(status, "started"), "none");
  }
});
