import assert from "node:assert/strict";
import { test } from "node:test";

import { okValue, rejectionOf } from "./mock-assert.ts";
import {
  pick,
  sendAndWait,
  startChat,
  summaryOf,
  waitFor,
  type HandoffRig,
} from "./mock-handoff-rig.ts";

const WAIT = "Wait for the turn to end, or Stop it";

async function planOnClaude(rig: HandoffRig): Promise<void> {
  const saved = await rig.api.changeSettings(rig.chat, {
    subagents: null,
    default_model: null,
    permission_mode: "auto",
    plan: "on",
    effort: "high",
    expected_settings_revision: null,
  });

  okValue(saved);
}

test("picking another agent sets the chat's agent and sends nothing", async () => {
  const rig = await startChat(1);
  const turnsBefore = rig.store.blocks.newestUserOrdinal();
  const reply = okValue(await pick(rig, { harness: "codex", model: "gpt-5.5" }));

  assert.equal(reply.changed, true);
  assert.equal(reply.switched.agent.harness, "codex");
  assert.equal(reply.switched.pending?.from.harness, "claude");
  assert.equal(summaryOf(rig).harness, "codex");
  assert.equal(summaryOf(rig).pending_switch?.kind, "switched");
  assert.equal(rig.store.blocks.newestUserOrdinal(), turnsBefore);
  assert.ok(rig.api.server.journal.events.some((e) => e.type === "conversation.agent_switched"));
});

test("refuses the pick while a turn runs and shows why", async () => {
  const rig = await startChat(1);
  const running = rig.api.server.journal.conversations.get(rig.chat);

  rig.app.outbox.send(rig.chat, "wait here /approve", rig.envId);
  await waitFor(() => running?.activeRun !== null, "a running turn");

  const refused = await pick(rig, { harness: "codex" });

  assert.equal(rejectionOf(refused), "switch_running");
  assert.equal(refused.kind === "rejected" && refused.error.message, WAIT);
  assert.equal(summaryOf(rig).harness, "claude");
});

test("refuses a pick made on a view that missed a newer message", async () => {
  const rig = await startChat(2);
  const stale = await pick(rig, {
    harness: "codex",
    last_ordinal: rig.store.blocks.newestUserOrdinal() - 1,
  });

  assert.equal(rejectionOf(stale), "switch_stale");
  assert.equal(summaryOf(rig).harness, "claude");
  assert.equal(summaryOf(rig).pending_switch, undefined);
});

test("picking the original agent back undoes the switch and restores its controls", async () => {
  const rig = await startChat(1, ["claude", "pi"]);

  await planOnClaude(rig);
  okValue(await pick(rig, { harness: "pi" }));
  assert.equal(summaryOf(rig).plan, "off");

  const back = okValue(await pick(rig, { harness: "claude" }));

  assert.equal(back.switched.pending, null);
  assert.equal(summaryOf(rig).harness, "claude");
  assert.equal(summaryOf(rig).pending_switch, undefined);
  assert.deepEqual(
    [summaryOf(rig).permission_mode, summaryOf(rig).plan, summaryOf(rig).effort],
    ["auto", "on", "high"],
  );
});

test("plan mode on Claude becomes Ask on Pi and the pending switch says so", async () => {
  const rig = await startChat(1, ["claude", "pi"]);

  await planOnClaude(rig);

  const reply = okValue(await pick(rig, { harness: "pi" }));

  assert.equal(reply.switched.controls.permission_mode, "ask");
  assert.equal(reply.switched.controls.plan, "off");
  assert.equal(reply.switched.pending?.mode_note, "Ask (no plan mode on Pi)");
  assert.deepEqual(reply.switched.pending?.from_controls, {
    permission_mode: "auto",
    plan: "on",
    effort: "high",
  });
});

test("a fresh session on the same agent waits as a fresh pending switch", async () => {
  const rig = await startChat(1);
  const reply = okValue(await pick(rig, { harness: "claude", fresh: true }));

  assert.equal(reply.changed, true);
  assert.equal(reply.switched.pending?.kind, "fresh");
  assert.equal(summaryOf(rig).harness, "claude");
});

test("a fresh session on a different agent is refused as invalid", async () => {
  const rig = await startChat(1);

  assert.equal(rejectionOf(await pick(rig, { harness: "codex", fresh: true })), "invalid");
});

test("an agent the server has not enabled is refused as unsupported", async () => {
  const rig = await startChat(1);

  assert.equal(rejectionOf(await pick(rig, { harness: "opencode" })), "unsupported");
});

test("picking the agent the chat is already on changes nothing", async () => {
  const rig = await startChat(1);
  const reply = okValue(await pick(rig, { harness: "claude" }));

  assert.equal(reply.changed, false);
  assert.equal(reply.switched.pending, null);
});

test("the pick is allowed again once the running turn ends", async () => {
  const rig = await startChat(1);

  await sendAndWait(rig, "one more");

  assert.equal(okValue(await pick(rig, { harness: "codex" })).changed, true);
});

test("refuses a pick made on a sheet that missed another device's switch", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "codex" }));

  const stale = await pick(rig, {
    harness: "claude",
    expected_agent: { harness: "claude", model: "default" },
  });

  assert.equal(rejectionOf(stale), "switch_stale");

  const current = await pick(rig, {
    harness: "claude",
    expected_agent: { harness: "codex", model: "default" },
  });

  assert.equal(okValue(current).changed, true);
});
