import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { approvalCardView } from "../approvals/approval-card-state.ts";
import { sendApprovalDecision } from "../approvals/approval-decision.ts";
import { createAppSession, type AppSession } from "../app/app-session.ts";
import type { Block } from "../contract/run/block-contract.ts";
import { createConversation } from "../conversations/conversation-create.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";

const clock = {
  now: () => Date.now(),
  setTimeout: (run: () => void, ms: number) => setTimeout(run, ms / 100),
  clearTimeout: (handle: unknown) => clearTimeout(handle as ReturnType<typeof setTimeout>),
};

async function sleep(): Promise<void> {}

async function waitFor(check: () => boolean, label: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (!check()) {
    if (Date.now() > deadline) {
      assert.fail(`timed out waiting for ${label}`);
    }

    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

function device(api: MockApi): AppSession {
  return createAppSession({
    environment: { key: "test", label: "Test", current: true },
    api,
    storage: memoryStorage(),
    clock,
    onConversationsChanged: () => {},
    onUnauthorized: () => assert.fail("unexpected 401"),
  });
}

async function openTranscript(app: AppSession, conversationId: string): Promise<TranscriptStore> {
  const store = app.sync.view(conversationId);

  await waitFor(() => store.phase().kind === "ready", "transcript ready");
  return store;
}

async function start(text: string) {
  const api = createMockApi({ stepDelayMs: 1 });
  const app = device(api);
  const conversationId = uuidV7();

  await app.sync.connect();
  assert.equal((await createConversation(api, conversationId, null)).kind, "created");

  const store = await openTranscript(app, conversationId);
  const environment = app.sync.snapshot().environment?.environment_id ?? assert.fail("no env");

  app.outbox.send(conversationId, text, environment);
  await waitFor(() => approvalOf(store) !== undefined, "approval block");

  return { api, app, conversationId, store };
}

function blocksOf(store: TranscriptStore): Block[] {
  return store.blocks.order().flatMap((id) => store.blocks.get(id) ?? []);
}

function approvalOf(store: TranscriptStore): Extract<Block, { kind: "approval" }> | undefined {
  return blocksOf(store).find((block) => block.kind === "approval");
}

function replyText(store: TranscriptStore): string | undefined {
  return blocksOf(store).find((block) => block.kind === "assistant_text")?.text;
}

function hasEnded(store: TranscriptStore): boolean {
  return blocksOf(store).some((block) => block.kind === "run_status");
}

test("allow continues the run with Done.", async () => {
  const { api, app, store } = await start("please /approve");
  const approval = approvalOf(store);

  assert.ok(approval?.status === "pending");
  assert.equal(approval.tool_name, "Bash");
  assert.equal(approval.summary, "touch demo.txt");
  assert.equal(api.server.listConversations().conversations[0]?.status, "needs_attention");

  const reply = await api.decideApproval(approval.approval_id, { decision: "allow" });
  assert.equal(reply.kind === "ok" && reply.value.status, "allowed");

  await waitFor(() => hasEnded(store), "run end");
  assert.equal(approvalOf(store)?.status, "allowed");
  assert.equal(replyText(store), "Done.");
  assert.equal(api.server.listConversations().conversations[0]?.status, "idle");
  app.dispose();
});

test("deny continues with Okay, skipped. and answers follow first-wins rules", async () => {
  const { api, app, store } = await start("please /approve");
  const id = approvalOf(store)?.approval_id ?? assert.fail("no approval");

  assert.equal((await api.decideApproval(id, { decision: "deny" })).kind, "ok");
  await waitFor(() => hasEnded(store), "run end");
  assert.equal(replyText(store), "Okay, skipped.");

  const replay = await api.decideApproval(id, { decision: "deny" });
  const other = await api.decideApproval(id, { decision: "allow" });
  const unknown = await api.decideApproval(uuidV7(), { decision: "allow" });

  assert.equal(replay.kind === "ok" && replay.value.status, "denied");
  assert.equal(
    other.kind === "rejected" && `${other.status} ${other.error.error}`,
    "409 approval_resolved",
  );
  assert.equal(unknown.kind === "rejected" && unknown.status, 404);
  app.dispose();
});

test("a run that ends while pending expires the approval", async () => {
  const { api, app, store } = await start("please /approve-hang");

  await waitFor(() => approvalOf(store)?.status === "expired", "expired approval");
  assert.ok(hasEnded(store));

  const id = approvalOf(store)?.approval_id ?? assert.fail("no approval");
  const late = await api.decideApproval(id, { decision: "allow" });
  assert.equal(late.kind === "rejected" && late.status, 409);
  app.dispose();
});

test("one device answers and the other device's card resolves without buttons", async () => {
  const { api, app, conversationId, store } = await start("please /approve");
  const phone = device(api);

  await phone.sync.connect();

  const phoneStore = await openTranscript(phone, conversationId);
  const pending = approvalOf(phoneStore);
  assert.ok(pending);
  assert.equal(approvalCardView(pending.status, { kind: "idle" }).kind, "pending");

  const [mac, late] = await Promise.all([
    sendApprovalDecision({ api: app.api, sleep }, pending.approval_id, "allow"),
    sendApprovalDecision({ api: phone.api, sleep }, pending.approval_id, "deny"),
  ]);

  assert.deepEqual([mac, late], [{ kind: "decided", status: "allowed" }, { kind: "conflict" }]);
  await waitFor(() => approvalOf(phoneStore)?.status === "allowed", "phone sees the answer");

  const view = approvalCardView(approvalOf(phoneStore)?.status ?? "pending", { kind: "idle" });
  assert.deepEqual(view, { kind: "resolved", status: "allowed", label: "Allowed" });
  assert.equal(approvalOf(store)?.status, "allowed");
  phone.dispose();
  app.dispose();
});
