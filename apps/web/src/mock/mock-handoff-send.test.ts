import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { queueNextCommand } from "../send/send-entry.ts";
import { upsertBlocks } from "./mock-block-order.ts";
import { okValue, rejectionOf } from "./mock-assert.ts";
import { blocksOf, pick, sendAndWait, startChat, summaryOf } from "./mock-handoff-rig.ts";
import { newestUserOrdinal } from "./mock-rewind-turns.ts";

test("the preview reads the brief with its size from the chat's own turns", async () => {
  const rig = await startChat(2);

  okValue(await pick(rig, { harness: "codex" }));

  const preview = okValue(await rig.api.getHandoff(rig.chat));

  assert.equal(preview.refusal, null);
  assert.equal(preview.pending?.from.harness, "claude");
  assert.match(preview.brief?.text ?? "", /^Earlier conversation in this chat with Claude/);
  assert.match(preview.brief?.text ?? "", /User:\nprompt 0/);
  assert.equal(
    preview.brief?.tokens,
    Math.ceil(new TextEncoder().encode(preview.brief?.text).length / 4),
  );
});

test("a chat with no turns has nothing to hand over", async () => {
  const rig = await startChat(0);

  okValue(await pick(rig, { harness: "codex" }));

  const preview = okValue(await rig.api.getHandoff(rig.chat));

  assert.equal(preview.brief, null);
  assert.equal(preview.refusal, null);
});

test("with no pick waiting the preview has no pending switch", async () => {
  const rig = await startChat(1);

  assert.equal(okValue(await rig.api.getHandoff(rig.chat)).pending, null);
});

test("the first send after a pick writes the divider just above its message", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "codex", model: "gpt-5.5" }));

  const brief = okValue(await rig.api.getHandoff(rig.chat)).brief;
  const sent = await sendAndWait(rig, "build it");
  const order = rig.store.blocks.order();
  const divider = blocksOf(rig).find((block) => block.kind === "agent_switch");

  assert.ok(divider?.kind === "agent_switch");
  assert.equal(order[order.indexOf(divider.block_id) + 1], sent);
  assert.equal(divider.agent, "codex");
  assert.equal(divider.model, "gpt-5.5");
  assert.equal(divider.switch_kind, "switched");
  assert.equal(divider.brief_tokens, brief?.tokens);
  assert.equal(summaryOf(rig).pending_switch, undefined);
  assert.ok(rig.api.server.journal.events.some((event) => event.type === "run.handoff"));
});

test("View brief serves the exact text the chip showed from the blob route", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "codex" }));

  const brief = okValue(await rig.api.getHandoff(rig.chat)).brief;

  await sendAndWait(rig, "build it");

  const divider = blocksOf(rig).find((block) => block.kind === "agent_switch");
  const blobId = divider?.kind === "agent_switch" ? divider.brief_blob_id : null;

  assert.ok(blobId);
  assert.equal(okValue(await rig.api.getBlob(blobId)), brief?.text);
});

test("a later message on the same agent writes no second divider", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "codex" }));
  await sendAndWait(rig, "build it");
  await sendAndWait(rig, "and then");

  assert.equal(blocksOf(rig).filter((block) => block.kind === "agent_switch").length, 1);
});

test("a switch with nothing to hand over writes a divider without a brief", async () => {
  const rig = await startChat(0);

  okValue(await pick(rig, { harness: "codex" }));
  await sendAndWait(rig, "start here");

  const divider = blocksOf(rig).find((block) => block.kind === "agent_switch");

  assert.ok(divider?.kind === "agent_switch");
  assert.equal(divider.brief_tokens, null);
  assert.equal(divider.brief_blob_id, null);
});

test("a fresh session divider says fresh and keeps the agent", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", fresh: true }));
  await sendAndWait(rig, "again");

  const divider = blocksOf(rig).find((block) => block.kind === "agent_switch");

  assert.ok(divider?.kind === "agent_switch");
  assert.equal(divider.switch_kind, "fresh");
  assert.equal(divider.agent, "claude");
});

test("going back to an agent that already ran resumes it with only the missed turns", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "codex" }));
  await sendAndWait(rig, "codex did this");

  const back = okValue(await pick(rig, { harness: "claude" }));
  const brief = okValue(await rig.api.getHandoff(rig.chat)).brief;

  assert.equal(back.switched.pending?.resumes, true);
  assert.match(brief?.text ?? "", /^Since you last ran, in this chat:/);
  assert.match(brief?.text ?? "", /codex did this/);
  assert.doesNotMatch(brief?.text ?? "", /prompt 0/);
});

test("a last message too long to hand over refuses the preview and the send", async () => {
  const rig = await startChat(0);
  const chat = rig.api.server.journal.conversations.get(rig.chat);

  assert.ok(chat);
  upsertBlocks(chat, [
    {
      block_id: "cmd:long",
      ordinal: 1,
      command_id: null,
      run_id: null,
      kind: "user_text",
      text: "x".repeat(70_000),
      status: "completed",
      recovery: null,
    },
  ]);
  okValue(await pick(rig, { harness: "codex", last_ordinal: newestUserOrdinal(chat) }));

  const preview = okValue(await rig.api.getHandoff(rig.chat));
  const sent = await rig.api.submitCommand(
    rig.chat,
    queueNextCommand(uuidV7(), "next", null, rig.envId),
  );

  assert.equal(preview.brief, null);
  assert.match(preview.refusal ?? "", /too long to hand over/);
  assert.equal(rejectionOf(sent), "handoff_too_long");
});
