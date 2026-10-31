import assert from "node:assert/strict";
import { test } from "node:test";

import { environmentId, runStatuses, start, waitFor } from "./mock-flow-rig.ts";

test("create conversation → send → streamed reply → completed", async () => {
  const { app, conversationId, store } = await start();
  const sent = app.outbox.send(conversationId, "hello mock", environmentId(app));

  await waitFor(() => runStatuses(store).includes("completed"), "completed run");

  const kinds = store.blocks.order().map((id) => store.blocks.get(id)?.kind);
  const user = store.blocks.get(`cmd:${sent.command.command_id}`);
  const reply = store.blocks
    .order()
    .map((id) => store.blocks.get(id))
    .find((block) => block?.kind === "assistant_text");

  assert.deepEqual(kinds, ["user_text", "reasoning", "assistant_text", "run_status"]);
  assert.ok(user?.kind === "user_text");
  assert.equal(user.text, "hello mock");
  assert.equal(user.status, "completed");
  assert.ok(reply?.kind === "assistant_text" && reply.text.startsWith("You said: “hello mock”"));
  assert.equal(app.outbox.entries().length, 0);
  app.dispose();
});

test("a page read mid-run carries the run's start, and none once it ends", async () => {
  const { api, app, conversationId, store } = await start();

  app.outbox.send(conversationId, "slow /work", environmentId(app));
  await waitFor(() => store.activeRunId() !== null, "active run");

  const running = await api.getBlocks(conversationId, null);

  assert.ok(running.kind === "ok");
  assert.equal(running.value.active_run?.run_id, store.activeRunId());
  assert.ok(Number.isFinite(Date.parse(running.value.active_run?.started_at ?? "")));

  await waitFor(() => runStatuses(store).includes("completed"), "completed run");

  const ended = await api.getBlocks(conversationId, null);

  assert.ok(ended.kind === "ok");
  assert.equal(ended.value.active_run, undefined);
  app.dispose();
});

test("a failed run pauses the queue until it is resumed", async () => {
  const { api, app, conversationId, store } = await start();
  const environment = environmentId(app);

  app.outbox.send(conversationId, "please /fail", environment);
  await waitFor(() => runStatuses(store).includes("failed"), "failed run");

  const next = app.outbox.send(conversationId, "after the failure", environment);
  await waitFor(
    () => store.blocks.get(`cmd:${next.command.command_id}`) !== undefined,
    "queued command",
  );
  await new Promise((resolve) => setTimeout(resolve, 20));

  const paused = api.server.listConversations().conversations[0];
  assert.equal(paused?.status, "paused");
  assert.equal(paused?.queue_paused_reason, "run failed");
  assert.deepEqual(runStatuses(store), ["failed"]);

  const resumed = await api.resumeQueue(conversationId);
  assert.equal(resumed.kind, "ok");
  await waitFor(() => runStatuses(store).includes("completed"), "run after resume");
  assert.equal(api.server.listConversations().conversations[0]?.status, "idle");
  app.dispose();
});

test("a reply lost after commit is retried with the same id and stored once", async () => {
  const { api, app, conversationId, store } = await start();

  api.setNetwork({ mode: "drop_after_commit" });
  const sent = app.outbox.send(conversationId, "lossy network", environmentId(app));

  await waitFor(() => app.outbox.entries()[0]?.kind === "pending", "pending entry");
  api.setNetwork({ mode: "online" });
  await waitFor(() => runStatuses(store).includes("completed"), "completed run");

  const commands = [...api.server.journal.commands.values()].filter(
    (command) => command.receipt.kind === "queue_next",
  );
  assert.equal(commands.length, 1);
  assert.equal(commands[0]?.receipt.command_id, sent.command.command_id);
  app.dispose();
});

test("dispatch_unknown waits for the user, and mark done resumes the queue", async () => {
  const { api, app, conversationId, store } = await start();
  const environment = environmentId(app);
  const unknown = app.outbox.send(conversationId, "an /unknown outcome", environment);

  await waitFor(() => {
    const block = store.blocks.get(`cmd:${unknown.command.command_id}`);
    return block?.kind === "user_text" && block.status === "dispatch_unknown";
  }, "dispatch_unknown");

  const next = app.outbox.send(conversationId, "the next one", environment);
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(api.server.listConversations().conversations[0]?.status, "needs_attention");

  await api.resolveCommand(unknown.command.command_id, { action: "mark_done" });
  await waitFor(() => {
    const block = store.blocks.get(`cmd:${next.command.command_id}`);
    return block?.kind === "user_text" && block.status === "completed";
  }, "next command completed");
  app.dispose();
});

test("send again cancels the unknown command and runs one new command", async () => {
  const { api, app, conversationId, store } = await start();
  const unknown = app.outbox.send(conversationId, "an /unknown outcome", environmentId(app));
  const originalId = unknown.command.command_id;

  await waitFor(() => {
    const block = store.blocks.get(`cmd:${originalId}`);
    return block?.kind === "user_text" && block.status === "dispatch_unknown";
  }, "dispatch_unknown");

  const first = await api.sendAgain(originalId);
  const second = await api.sendAgain(originalId);

  assert.ok(first.kind === "ok" && second.kind === "ok");
  assert.equal(second.value.command_id, first.value.command_id);
  assert.notEqual(first.value.command_id, originalId);
  await waitFor(
    () => store.blocks.get(`cmd:${first.value.command_id}`) !== undefined,
    "new command",
  );

  const original = store.blocks.get(`cmd:${originalId}`);
  assert.ok(original?.kind === "user_text" && original.status === "cancelled");
  assert.equal(
    [...api.server.journal.commands.values()].filter((command) => command.text.includes("unknown"))
      .length,
    2,
  );
  assert.equal((await api.sendAgain("00000000-0000-7000-8000-000000000000")).kind, "rejected");
  app.dispose();
});

test("resync_required reloads the transcript and reconnects", async () => {
  const { api, app, conversationId, store } = await start();
  const phases: string[] = [];

  store.subscribePhase(() => phases.push(store.phase().kind));

  app.outbox.send(conversationId, "before restore", environmentId(app));
  await waitFor(() => runStatuses(store).includes("completed"), "completed run");

  api.restoreJournal();
  await waitFor(() => app.sync.snapshot().environment?.journal_generation === 2, "new generation");
  await waitFor(() => store.phase().kind === "ready", "ready again");
  assert.equal(runStatuses(store).length, 1);
  assert.ok(phases.includes("loading"));
  app.dispose();
});
