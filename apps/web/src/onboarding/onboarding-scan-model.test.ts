import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliView } from "../contract/agent/agent-cli-contract.ts";
import { scanOf, type QueryFacts } from "./onboarding-scan-model.ts";

const AGENTS: readonly AgentCliView[] = [];

function facts(patch: Partial<QueryFacts>): QueryFacts {
  return {
    status: "pending",
    agents: undefined,
    error: null,
    rescanning: false,
    slow: false,
    ...patch,
  };
}

test("an asleep machine is never scanned, so the page does not wait on it", () => {
  assert.deepEqual(scanOf("asleep", facts({})), { kind: "asleep" });
});

test("an unreachable machine reports why instead of a spinner", () => {
  assert.deepEqual(scanOf("unreachable", facts({})), {
    kind: "unreachable",
    message: "Can't reach this machine",
  });
});

test("a scan in flight is checking, and slow once it passes five seconds", () => {
  assert.deepEqual(scanOf("scan", facts({})), { kind: "checking", slow: false });
  assert.deepEqual(scanOf("scan", facts({ slow: true })), { kind: "checking", slow: true });
});

test("a finished scan carries its agents", () => {
  assert.deepEqual(scanOf("scan", facts({ status: "success", agents: AGENTS })), {
    kind: "found",
    agents: AGENTS,
    rescanning: false,
  });
});

test("a rescan keeps the old rows and marks them, never blanking the list", () => {
  const scan = scanOf("scan", facts({ status: "success", agents: AGENTS, rescanning: true }));

  assert.deepEqual(scan, { kind: "found", agents: AGENTS, rescanning: true });
});

test("a failed first scan is unreachable with the server's reason, not an empty list", () => {
  const scan = scanOf("scan", facts({ status: "error", error: "timed out" }));

  assert.deepEqual(scan, { kind: "unreachable", message: "timed out" });
});

test("a failed refetch after a good scan keeps showing the last good rows", () => {
  const scan = scanOf("scan", facts({ status: "error", agents: AGENTS, error: "timed out" }));

  assert.deepEqual(scan, { kind: "found", agents: AGENTS, rescanning: false });
});
