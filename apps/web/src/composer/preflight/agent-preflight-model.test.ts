import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliList, AgentCliStatus } from "../../contract/agent/agent-cli-contract.ts";
import { agentPreflight } from "./agent-preflight-model.ts";

function list(status: AgentCliStatus, fix: string | null): AgentCliList {
  return { environment_id: "e", agents: [{ harness: "claude", status, fix }] } as AgentCliList;
}

test("silent without data, harness, match, or when ready or unknown", () => {
  assert.equal(agentPreflight(undefined, "claude"), null);
  assert.equal(agentPreflight(list("signed_out", null), null), null);
  assert.equal(agentPreflight(list("signed_out", null), "codex"), null);
  assert.equal(agentPreflight(list("ready", null), "claude"), null);
  assert.equal(agentPreflight(list("unknown", "x"), "claude"), null);
});

test("names the status and carries trimmed fix text", () => {
  assert.deepEqual(agentPreflight(list("signed_out", " Run claude login "), "claude"), {
    text: "Claude Code is signed out.",
    fix: "Run claude login",
  });
  assert.equal(agentPreflight(list("not_installed", "  "), "claude")?.fix, null);
  assert.match(agentPreflight(list("too_old", null), "claude")?.text ?? "", /older/);
});
