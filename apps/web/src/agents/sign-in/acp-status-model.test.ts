import assert from "node:assert/strict";
import { test } from "node:test";

import type { AcpAgent } from "../../contract/agent/acp-agent-contract.ts";
import { acpFailureLine, acpStatusChip, acpVersionLine } from "./acp-status-model.ts";

const base: AcpAgent = { id: "hermes", label: "Hermes" };

test("an older server sends no status, so the card shows no chip", () => {
  assert.equal(acpStatusChip(base), null);
  assert.equal(acpVersionLine(base), "Not reported");
});

test("an agent never launched is muted, not failed", () => {
  const agent: AcpAgent = { ...base, status: { reach: "untried" } };

  assert.deepEqual(acpStatusChip(agent), { label: "Not used yet", tone: "muted" });
  assert.equal(acpFailureLine(agent), null);
});

test("a reachable agent shows the version it reported", () => {
  const agent: AcpAgent = { ...base, status: { reach: "reachable", version: "0.4.2" } };

  assert.deepEqual(acpStatusChip(agent), { label: "Reachable", tone: "ok" });
  assert.equal(acpVersionLine(agent), "0.4.2");
});

test("a failed launch shows its reason", () => {
  const agent: AcpAgent = { ...base, status: { reach: "failed", failure: "exited" } };

  assert.deepEqual(acpStatusChip(agent), { label: "Last launch failed", tone: "bad" });
  assert.equal(acpFailureLine(agent), "exited");
});
