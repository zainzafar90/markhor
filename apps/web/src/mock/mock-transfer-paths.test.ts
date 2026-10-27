import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import type { MockApi } from "./mock-api.ts";
import { summarize } from "./mock-summary.ts";
import { okValue, rejectionOf } from "./mock-assert.ts";
import { LOCAL, MAC, start, startRig, waitForState } from "./mock-transfer-rig.ts";

function send(api: MockApi, chat: string, text: string) {
  return api.submitCommand(chat, {
    command_id: uuidV7(),
    kind: "queue_next",
    text,
    settings: { model: null },
    expected_run_id: null,
    expected_environment_id: null,
  });
}

async function idle(api: MockApi, chat: string): Promise<void> {
  const deadline = Date.now() + 3_000;

  while (api.server.journal.conversations.get(chat)?.activeRun !== null) {
    assert.ok(Date.now() < deadline, "the run never ended");
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}

function chatMoveOf(api: MockApi, chat: string) {
  return [...summarize(api.server.journal), ...summarize(api.server.journal, true)].find(
    (each) => each.conversation_id === chat,
  )?.chat_move;
}

test("the source is locked while moving and a send is refused with chat_moving", async () => {
  const rig = startRig("Fix the parser", true, 40);
  const started = await start(rig, uuidV7());

  await waitForState(rig.vps, started.transfer_id, ["locked", "copied"]);

  assert.deepEqual(
    [chatMoveOf(rig.vps, rig.chat)?.direction, chatMoveOf(rig.vps, rig.chat)?.stage],
    ["to", "moving"],
  );
  assert.equal(rejectionOf(await send(rig.vps, rig.chat, "more")), "chat_moving");
});

test("queued messages arrive on the target in order and paused", async () => {
  const rig = startRig();

  await send(rig.vps, rig.chat, "break it /fail");
  await idle(rig.vps, rig.chat);
  okValue(await send(rig.vps, rig.chat, "second"));
  okValue(await send(rig.vps, rig.chat, "third"));

  const started = await start(rig, uuidV7());
  const done = await waitForState(rig.vps, started.transfer_id, ["committed"]);
  const arrived = rig.mac.server.journal.conversations.get(done.target_conversation_id);
  const queuedText = arrived?.queue.map((id) => rig.mac.server.journal.commands.get(id)?.text);

  assert.deepEqual(queuedText, ["second", "third"]);
  assert.equal(arrived?.pausedReason, "moved from vps");
});

test("a failed move unlocks the source and leaves no chat on the target", async () => {
  const rig = startRig("Fix the parser /move-fail");
  const started = await start(rig, uuidV7());
  const done = await waitForState(rig.vps, started.transfer_id, ["failed"]);

  assert.ok(done.reason?.includes("did not apply"));
  assert.equal(chatMoveOf(rig.vps, rig.chat), undefined);
  assert.equal(rig.mac.server.journal.conversations.size, 0);
  assert.equal(rig.vps.server.journal.conversations.get(rig.chat)?.archivedAt, null);
});

test("a silent target leaves the move unknown, and cancel unlocks the source", async () => {
  const rig = startRig("Fix the parser /move-unknown");
  const started = await start(rig, uuidV7());
  const waiting = await waitForState(rig.vps, started.transfer_id, ["unknown"]);

  assert.equal(waiting.reason, "mac did not answer in time");
  assert.equal(okValue(await rig.vps.resolveMove(started.transfer_id)).state, "unknown");

  const cancelled = okValue(await rig.vps.cancelMove(started.transfer_id));

  assert.equal(cancelled.state, "failed");
  assert.equal(chatMoveOf(rig.vps, rig.chat), undefined);
  assert.equal(rig.mac.server.journal.conversations.size, 0);
});

test("resolving an unknown move once the target answers commits it", async () => {
  const rig = startRig("Fix the parser /move-unknown-then-ok");
  const started = await start(rig, uuidV7());

  await waitForState(rig.vps, started.transfer_id, ["unknown"]);

  const resolved = okValue(await rig.vps.resolveMove(started.transfer_id));

  assert.equal(resolved.state, "committed");
  assert.equal(rig.mac.server.journal.conversations.has(resolved.target_conversation_id), true);
});

test("resolving an unknown move whose commit fails unlocks the source", async () => {
  const rig = startRig("Fix the parser /move-unknown-then-ok");
  const started = await start(rig, uuidV7());

  await waitForState(rig.vps, started.transfer_id, ["unknown"]);
  rig.mac.server.journal.harnesses = ["codex"];

  const resolved = okValue(await rig.vps.resolveMove(started.transfer_id));

  assert.equal(resolved.state, "failed");
  assert.equal(chatMoveOf(rig.vps, rig.chat), undefined);
});

test("cancel after commit changes nothing", async () => {
  const rig = startRig();
  const started = await start(rig, uuidV7());

  await waitForState(rig.vps, started.transfer_id, ["committed"]);

  assert.equal(okValue(await rig.vps.cancelMove(started.transfer_id)).state, "committed");
});

test("moving back is a new chat on the first machine, not an undo", async () => {
  const rig = startRig();
  const first = await start(rig, uuidV7());
  const done = await waitForState(rig.vps, first.transfer_id, ["committed"]);
  const back = okValue(
    await rig.vps.startMove({
      transfer_id: uuidV7(),
      conversation_id: done.target_conversation_id,
      source: MAC,
      target: LOCAL,
    }),
  );
  const settled = await waitForState(rig.vps, back.transfer_id, ["committed"]);

  assert.notEqual(settled.target_conversation_id, rig.chat);
  assert.equal(
    rig.vps.server.journal.conversations.get(settled.target_conversation_id)?.title,
    "Fix the parser",
  );
  assert.equal(chatMoveOf(rig.mac, done.target_conversation_id)?.stage, "moved");
});

test("an unknown move id is not found", async () => {
  const rig = startRig();

  assert.equal(rejectionOf(await rig.vps.getMove(uuidV7())), "not_found");
});
