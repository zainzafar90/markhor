import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { summarize } from "./mock-summary.ts";
import { okValue, rejectionOf } from "./mock-assert.ts";
import { LOCAL, MAC, start, startRig, waitForState } from "./mock-transfer-rig.ts";

function preview(rig: ReturnType<typeof startRig>) {
  return rig.vps.previewMove({ conversation_id: rig.chat, source: LOCAL, target: MAC });
}

test("the dry run lists what moves, the matched folder and an agent that is ready", async () => {
  const rig = startRig();
  const plan = okValue(await preview(rig));

  assert.equal(plan.source_name, "vps");
  assert.equal(plan.target_name, "mac");
  assert.deepEqual(plan.refusals, []);
  assert.equal(plan.moves.turns, 2);
  assert.equal(plan.folder.state, "matched");
  assert.equal(plan.folder.state === "matched" && plan.folder.uncommitted_files, 3);
  assert.deepEqual(plan.target_agent, { enabled: true, status: "ready" });
});

test("a repo the target lacks is refused with the add-it-first text", async () => {
  const rig = startRig("Fix the parser", false);
  const plan = okValue(await preview(rig));

  assert.equal(plan.folder.state, "missing");
  assert.deepEqual(
    plan.refusals.map((refusal) => [refusal.reason, refusal.message]),
    [["project_missing", "Add this repo on mac first"]],
  );
});

test("an agent the target has not enabled is a refusal, not a surprise", async () => {
  const rig = startRig();
  const chat = rig.vps.server.journal.conversations.get(rig.chat);

  assert.ok(chat);
  chat.harness = "codex";

  const plan = okValue(await preview(rig));

  assert.deepEqual(
    plan.refusals.map((refusal) => refusal.reason),
    ["agent_off"],
  );
  assert.equal(plan.target_agent.enabled, false);
});

test("a target that is offline answers the dry run with peer_unreachable", async () => {
  const rig = startRig("Fix the parser /move-offline");
  const result = await preview(rig);

  assert.equal(rejectionOf(result), "peer_unreachable");
  assert.ok(result.kind === "rejected" && result.error.message.includes("offline or asleep"));
});

test("a move goes preflight, locked, copied, committed", async () => {
  const rig = startRig();
  const first = await start(rig, uuidV7());
  const seen = new Set([first.state]);
  const deadline = Date.now() + 3_000;

  while (!seen.has("committed")) {
    assert.ok(Date.now() < deadline, "never committed");
    seen.add(okValue(await rig.vps.getMove(first.transfer_id)).state);
    await new Promise((resolve) => setTimeout(resolve, 0));
  }

  assert.ok(seen.has("preflight") && seen.has("committed"));
});

test("committing adds the chat on the target and archives the source with a link", async () => {
  const rig = startRig();
  const started = await start(rig, uuidV7());
  const done = await waitForState(rig.vps, started.transfer_id, ["committed"]);
  const arrived = summarize(rig.mac.server.journal).find(
    (chat) => chat.conversation_id === done.target_conversation_id,
  );
  const archived = summarize(rig.vps.server.journal, true).find(
    (chat) => chat.conversation_id === rig.chat,
  );

  assert.equal(arrived?.title, "Fix the parser");
  assert.equal(arrived?.chat_move?.direction, "from");
  assert.equal(arrived?.chat_move?.machine, "vps");
  assert.equal(arrived?.pending_switch?.kind, "moved");
  assert.equal(arrived?.pending_switch?.moved_from, "vps");
  assert.equal(archived?.chat_move?.stage, "moved");
  assert.equal(archived?.chat_move?.other_conversation_id, done.target_conversation_id);
  assert.equal(archived?.archived, true);
});

test("both journals tell the move: moved in, blocks moved, moved out", async () => {
  const rig = startRig();
  const started = await start(rig, uuidV7());

  await waitForState(rig.vps, started.transfer_id, ["committed"]);

  const macTypes = rig.mac.server.journal.events.map((event) => event.type);
  const vpsTypes = rig.vps.server.journal.events.map((event) => event.type);

  assert.ok(macTypes.includes("conversation.blocks_moved"));
  assert.ok(
    macTypes.indexOf("conversation.blocks_moved") < macTypes.indexOf("conversation.moved_in"),
  );
  assert.ok(vpsTypes.includes("conversation.moved_out"));
});

test("a resend of the same move returns the first one, another body conflicts", async () => {
  const rig = startRig();
  const id = uuidV7();
  const first = await start(rig, id);
  const again = okValue(
    await rig.vps.startMove({
      transfer_id: id,
      conversation_id: rig.chat,
      source: LOCAL,
      target: MAC,
    }),
  );
  const other = await rig.vps.startMove({
    transfer_id: id,
    conversation_id: uuidV7(),
    source: LOCAL,
    target: MAC,
  });

  assert.equal(again.replayed, true);
  assert.equal(again.target_conversation_id, first.target_conversation_id);
  assert.equal(rejectionOf(other), "transfer_id_conflict");
});

test("a move the dry run would refuse is not started", async () => {
  const rig = startRig("Fix the parser", false);
  const result = await rig.vps.startMove({
    transfer_id: uuidV7(),
    conversation_id: rig.chat,
    source: LOCAL,
    target: MAC,
  });

  assert.equal(rejectionOf(result), "move_refused");
  assert.ok(result.kind === "rejected" && result.error.message === "Add this repo on mac first");
});
