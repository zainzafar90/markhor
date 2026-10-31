import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { createAppSession } from "../app/app-session.ts";
import type { ConversationList } from "../contract/conversation/conversation-contract.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { autoTitle } from "./mock-title.ts";

const clock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms),
  clearTimeout: (handle: unknown) => clearTimeout(Number(handle)),
};

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    assert.ok(Date.now() < deadline, `timed out waiting for ${label}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

function titleIn(result: ApiResult<ConversationList> | null, id: string): string | undefined {
  return result?.kind === "ok"
    ? result.value.conversations.find((item) => item.conversation_id === id)?.title
    : undefined;
}

function titledSources(api: MockApi, id: string): string[] {
  return api.server.journal.events.flatMap((event) =>
    event.type === "conversation.titled" && event.conversation_id === id ? [event.data.source] : [],
  );
}

test("the auto title matches the server rule", () => {
  assert.equal(autoTitle("\n  Fix   the\tlogin \u001b test \nmore"), "Fix the login test");
  assert.equal(autoTitle(" \n\t"), null);
  assert.equal(autoTitle("a".repeat(60)), "a".repeat(60));
  assert.equal(
    autoTitle("Please refactor the payment retry logic so that it backs off correctly"),
    "Please refactor the payment retry logic so that it backs…",
  );
  assert.equal(autoTitle(`${"a".repeat(59)} tail`), `${"a".repeat(59)}…`);
  assert.equal(autoTitle("é".repeat(80)), `${"é".repeat(59)}…`);
});

test("titles reach the sidebar data live from the event stream", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  let latest: ApiResult<ConversationList> | null = null;
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock,
    onConversationsChanged: () => {
      void api.listConversations().then((result) => {
        latest = result;
      });
    },
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const id = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, id, null)).kind, "created");

  const environment = app.sync.snapshot().environment?.environment_id ?? "";

  app.outbox.send(id, "  Plan the   release\nwith notes", environment);
  await waitFor(() => titleIn(latest, id) === "Plan the release", "auto title");
  app.outbox.send(id, "a second message", environment);

  const renamed = await api.renameConversation(id, { title: " Release plan " });
  assert.equal(renamed.kind === "ok" && renamed.value.title, "Release plan");
  await waitFor(() => titleIn(latest, id) === "Release plan", "renamed title");

  const again = await api.renameConversation(id, { title: "Release plan" });
  assert.equal(again.kind === "ok" && again.value.replayed, true);
  assert.deepEqual(titledSources(api, id), ["auto", "user"]);
  app.dispose();
});

test("the mock rejects invalid renames and never auto titles over one", async () => {
  const api = createMockApi({ stepDelayMs: 1 });
  const id = uuidV7();

  await createConversation(api, id, null);

  for (const title of ["", "   ", "x".repeat(121), "bell\u0007"]) {
    const result = await api.renameConversation(id, { title });
    assert.equal(result.kind === "rejected" && result.error.error, "invalid", title);
  }

  const missing = await api.renameConversation(uuidV7(), { title: "Fine" });
  assert.equal(missing.kind === "rejected" && missing.error.error, "not_found");

  assert.equal((await api.renameConversation(id, { title: "New chat" })).kind, "ok");
  const sent = await api.submitCommand(id, {
    command_id: uuidV7(),
    kind: "queue_next",
    text: "would be a title",
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: null,
  });
  assert.equal(sent.kind, "ok");
  assert.equal(titleIn(await api.listConversations(), id), "New chat");
  assert.deepEqual(titledSources(api, id), ["user"]);
});
