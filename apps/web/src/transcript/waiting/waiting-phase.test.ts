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

test("an ended run ends a dispatching or running turn", () => {
  assert.equal(waitingKind("dispatching", "ended"), "none");
  assert.equal(waitingKind("running", "ended"), "none");
});

test("unaccepted and queued sends show queued, even behind a live run", () => {
  for (const run of ["pending", "started", "ended"] as const) {
    assert.equal(waitingKind("sending", run), "queued");
    assert.equal(waitingKind("queued", run), "queued");
  }
});

test("a steer keeps the running turn's line", () => {
  assert.equal(waitingKind("steering", "started"), "working");
});

test("failed, finished and cancelled states show nothing", () => {
  const shown = ["sending", "queued", "dispatching", "running", "steering"];

  for (const status of COMMAND_STATUSES.filter((s) => !shown.includes(s))) {
    assert.equal(waitingKind(status, "started"), "none");
  }
});
