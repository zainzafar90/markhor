import assert from "node:assert/strict";
import { mock as fake, test } from "node:test";

import { readAgentCliList } from "../contract/agent/agent-cli-contract.ts";
import { createMockApi } from "./mock-api.ts";

function mock() {
  return createMockApi({ stepDelayMs: 1 });
}

test("the mock list reads through the real contract and shows all four statuses across five agents", async () => {
  const result = await mock().listAgents(false);

  assert.equal(result.kind, "ok");

  if (result.kind === "ok") {
    const again = readAgentCliList(JSON.parse(JSON.stringify(result.value)));

    assert.deepEqual(
      again.agents.map((agent) => agent.status),
      ["ready", "too_old", "signed_out", "not_installed", "not_installed"],
    );
  }
});

test("a second update press while one runs follows the first instead of starting another", async () => {
  const api = mock();
  const first = await api.startAgentUpdate("codex");
  const second = await api.startAgentUpdate("codex");

  assert.equal(first.kind === "ok" && first.value.replayed, false);
  assert.equal(second.kind === "ok" && second.value.replayed, true);
});

test("an agent that is not installed cannot be updated", async () => {
  const result = await mock().startAgentUpdate("pi");

  assert.equal(result.kind, "rejected");
});

test("a finished update changes the version the list shows", async () => {
  const api = mock();

  fake.timers.enable({ apis: ["setTimeout"] });

  try {
    const started = api.startAgentUpdate("codex");

    fake.timers.tick(1);
    await started;
    fake.timers.tick(2_000);
  } finally {
    fake.timers.reset();
  }

  const listed = await api.listAgents(false);
  const codex =
    listed.kind === "ok" ? listed.value.agents.find((a) => a.harness === "codex") : null;

  assert.equal(codex?.version, "0.164.0");
  assert.equal(codex?.update?.outcome, "updated");
});
