import assert from "node:assert/strict";
import { test } from "node:test";

import {
  ANTIGRAVITY_STATUSES,
  type AntigravityView,
} from "../contract/agent/antigravity-contract.ts";
import { antigravityRow, isAntigravityBusy } from "./antigravity-model.ts";

function view(patch: Partial<AntigravityView> = {}): AntigravityView {
  return {
    status: "ready",
    version: "1.4.5",
    loaded: true,
    problem: null,
    authorization_url: null,
    ...patch,
  };
}

test("each state offers the one action that moves it forward", () => {
  const actions = ANTIGRAVITY_STATUSES.map((status) => antigravityRow(view({ status })).action);

  assert.deepEqual(actions, ["none", "install", "cancel", "sign-in", "cancel", "none", "check"]);
});

test("signed out and ready read honestly from the status", () => {
  assert.equal(antigravityRow(view({ status: "signed_out" })).label, "Signed out");
  assert.equal(antigravityRow(view({ status: "ready" })).label, "Ready");
  assert.equal(antigravityRow(view({ status: "ready" })).tone, "ok");
});

test("an unsupported computer says so and offers nothing", () => {
  const row = antigravityRow(view({ status: "unsupported", version: null }));

  assert.equal(row.action, "none");
  assert.match(row.note ?? "", /no Antigravity download/);
});

test("a failed job shows its plain reason and no raw text", () => {
  const row = antigravityRow(
    view({ status: "not_installed", version: null, problem: "checksum_mismatch" }),
  );

  assert.match(row.note ?? "", /checksum/);
  assert.equal(row.action, "install");
});

test("an installed agent the server has not loaded asks for a restart", () => {
  assert.match(antigravityRow(view({ loaded: false })).note ?? "", /Restart/);
  assert.equal(antigravityRow(view({ loaded: true })).note, null);
  assert.equal(antigravityRow(view({ status: "not_installed", loaded: false })).note, null);
});

test("only a running job counts as busy", () => {
  assert.equal(isAntigravityBusy(undefined), false);
  assert.equal(isAntigravityBusy(view({ status: "installing" })), true);
  assert.equal(isAntigravityBusy(view({ status: "signing_in" })), true);
  assert.equal(isAntigravityBusy(view()), false);
});
