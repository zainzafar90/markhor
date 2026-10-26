import assert from "node:assert/strict";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import type { Block } from "../contract/block-contract.ts";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import type { SwitchAgentReply, SwitchAgentRequest } from "../contract/handoff-contract.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import type { OutboxClock } from "../send/send-attempt.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

function fastClock(): OutboxClock {
  const timers = new Map<number, ReturnType<typeof setTimeout>>();
  let next = 1;

  return {
    now: () => Date.now(),
    setTimeout(run, ms) {
      const id = next;

      next += 1;
      timers.set(id, setTimeout(run, ms / 100));

      return id;
    },
    clearTimeout(handle) {
      if (typeof handle === "number") {
        clearTimeout(timers.get(handle));
        timers.delete(handle);
      }
    },
  };
}

export async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    if (Date.now() > deadline) {
      assert.fail(`timed out waiting for ${label}`);
    }

    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

export type HandoffRig = {
  api: MockApi;
  app: AppSession;
  chat: string;
  store: TranscriptStore;
  envId: string;
};

function endedRuns(store: TranscriptStore): number {
  return store.blocks.order().filter((id) => id.startsWith("run:")).length;
}

export async function sendAndWait(rig: HandoffRig, text: string): Promise<string> {
  const before = endedRuns(rig.store);
  const sent = rig.app.outbox.send(rig.chat, text, rig.envId);

  await waitFor(
    () =>
      endedRuns(rig.store) > before &&
      rig.api.server.journal.conversations.get(rig.chat)?.activeRun === null,
    `a turn for ${text.slice(0, 20)}`,
  );

  return `cmd:${sent.command.command_id}`;
}

export async function startChat(
  turns: number,
  harnesses: readonly ("claude" | "codex" | "opencode")[] = ["claude", "codex"],
): Promise<HandoffRig> {
  const api = createMockApi({ stepDelayMs: 1, harnesses });
  const app = createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock: fastClock(),
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
  const chat = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, chat, null)).kind, "created");

  const store = app.sync.view(chat);
  const envId = app.sync.snapshot().environment?.environment_id ?? assert.fail("no environment");
  const rig = { api, app, chat, store, envId };

  await waitFor(() => store.phase().kind === "ready", "transcript ready");

  for (let turn = 0; turn < turns; turn += 1) {
    await sendAndWait(rig, `prompt ${turn}`);
  }

  return rig;
}

export function pick(
  rig: HandoffRig,
  patch: Partial<SwitchAgentRequest> & Pick<SwitchAgentRequest, "harness">,
): Promise<ApiResult<SwitchAgentReply>> {
  return rig.api.switchAgent(rig.chat, {
    fresh: false,
    last_ordinal: rig.store.blocks.newestUserOrdinal(),
    ...patch,
  });
}

export function summaryOf(rig: HandoffRig): ConversationSummary {
  const found = rig.api.server
    .listConversations()
    .conversations.find((each) => each.conversation_id === rig.chat);

  return found ?? assert.fail("chat missing from the list");
}

export function blocksOf(rig: HandoffRig): Block[] {
  return rig.store.blocks.order().flatMap((id) => rig.store.blocks.get(id) ?? []);
}

export function okValue<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));

  return result.value;
}

export function rejectionOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));

  return result.error.error;
}
