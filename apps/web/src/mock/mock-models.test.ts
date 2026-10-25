import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createConversation, PROJECTLESS } from "../conversations/conversation-create.ts";
import { createMockApi } from "./mock-api.ts";
import { mockAgentDefault } from "./mock-models.ts";

const noSleep = async (): Promise<void> => {};

const REJECTED = ["", " opus ", "opus ", "m".repeat(129), "-m", "a\u0007b", "a\nb", "a\u0000b"];

async function chat(): Promise<{ api: ReturnType<typeof createMockApi>; id: string }> {
  const api = createMockApi({ stepDelayMs: 1, harnesses: ["claude"] });
  const id = uuidV7();
  const outcome = await createConversation(api, id, "claude", PROJECTLESS, noSleep);

  assert.ok(outcome.kind === "created");

  return { api, id };
}

function send(api: ReturnType<typeof createMockApi>, id: string, model: string) {
  return api.submitCommand(id, {
    command_id: uuidV7(),
    kind: "queue_next",
    text: "hi",
    settings: { model },
    expected_run_id: null,
    expected_environment_id: null,
  });
}

test("mock settings take the raw id like the server: no trimming", async () => {
  const { api, id } = await chat();

  for (const bad of REJECTED) {
    const result = await api.changeSettings(id, {
      subagents: null,
      default_model: bad,
      permission_mode: null,
      plan: null,
      effort: null,
      expected_settings_revision: null,
    });

    assert.ok(result.kind === "rejected", JSON.stringify(bad));
    assert.equal(result.error.error, "invalid");
  }

  const longest = await api.changeSettings(id, {
    subagents: null,
    default_model: "m".repeat(128),
    permission_mode: null,
    plan: null,
    effort: null,
    expected_settings_revision: null,
  });

  assert.ok(longest.kind === "ok");
  assert.equal(api.server.listConversations().conversations[0]?.default_model, "m".repeat(128));
});

test("mock commands reject the same model ids the server does", async () => {
  const { api, id } = await chat();

  for (const bad of REJECTED) {
    const result = await send(api, id, bad);

    assert.ok(result.kind === "rejected", JSON.stringify(bad));
    assert.equal(result.error.error, "invalid");
  }

  assert.equal((await send(api, id, "m".repeat(128))).kind, "ok");
});

test("a Default run reports the agent's own default, not a fixed model", () => {
  assert.equal(mockAgentDefault("codex"), "gpt-5.5-codex", "matches the picker's Default label");
  assert.equal(mockAgentDefault("claude"), "claude-default");
});

test("mock settings conflict from a stale revision and replay the same value", async () => {
  const { api, id } = await chat();
  const pick = (model: string, expected: number) =>
    api.changeSettings(id, {
      subagents: null,
      default_model: model,
      permission_mode: null,
      plan: null,
      effort: null,
      expected_settings_revision: expected,
    });
  const first = await pick("opus", 0);

  assert.ok(first.kind === "ok");

  const stale = await pick("sonnet", 0);
  const again = await pick("opus", 0);
  const listed = api.server.listConversations().conversations[0];

  assert.ok(stale.kind === "rejected");
  assert.equal(stale.error.error, "settings_conflict");
  assert.ok(again.kind === "ok" && again.value.replayed);
  assert.equal(listed?.settings_revision, first.value.settings_revision);
});
