import assert from "node:assert/strict";
import { test } from "node:test";

import { okValue, rejectionOf } from "./mock-assert.ts";
import { blocksOf, pick, sendAndWait, startChat, summaryOf } from "./mock-handoff-rig.ts";
import { PERSONAL_ID, WORK_ID } from "./mock-accounts-seed.ts";

test("picking another account of the same agent switches in the same chat", async () => {
  const rig = await startChat(1);
  const reply = okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));

  assert.equal(reply.changed, true);
  assert.equal(reply.switched.agent.account, PERSONAL_ID);
  assert.equal(reply.switched.pending?.from.account, undefined);
  assert.equal(summaryOf(rig).account_id, PERSONAL_ID);
  assert.equal(summaryOf(rig).conversation_id, rig.chat);
});

test("picking the account the chat is already on changes nothing", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));

  const again = okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));

  assert.equal(again.changed, false);
});

test("picking the Default account after a pick undoes it and drops the account", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));

  const back = okValue(await pick(rig, { harness: "claude" }));

  assert.equal(back.switched.agent.account, undefined);
  assert.equal(back.switched.pending, null);
  assert.equal(summaryOf(rig).account_id, undefined);
});

test("an account that does not exist is refused as not found", async () => {
  const rig = await startChat(1);
  const refused = await pick(rig, {
    harness: "claude",
    account: "01920000-0000-7000-8000-0000000000ff",
  });

  assert.equal(rejectionOf(refused), "not_found");
});

test("an account of another agent is refused, so a Claude chat never gets a Codex folder", async () => {
  const rig = await startChat(1);
  const refused = await pick(rig, {
    harness: "claude",
    account: "01920000-0000-7000-8000-00000000a003",
  });

  assert.equal(rejectionOf(refused), "invalid");
});

test("the next send writes a divider that names the account by its label", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));
  await sendAndWait(rig, "after the switch");

  const divider = blocksOf(rig).find((block) => block.kind === "agent_switch");

  assert.equal(divider?.kind === "agent_switch" ? divider.account : null, "Personal");
});

test("going back to an account that already ran resumes its own session", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));
  await sendAndWait(rig, "on personal");

  const back = okValue(await pick(rig, { harness: "claude" }));

  assert.equal(back.switched.pending?.resumes, true);
  assert.equal(back.switched.pending?.from.account, PERSONAL_ID);
});

test("an account that never ran in the chat starts fresh instead of resuming", async () => {
  const rig = await startChat(1);
  const reply = okValue(await pick(rig, { harness: "claude", account: WORK_ID }));

  assert.equal(reply.switched.pending?.resumes, false);
});

test("a limit end names the account its run used, even after the chat moves to Default", async () => {
  const rig = await startChat(1);

  okValue(await pick(rig, { harness: "claude", account: PERSONAL_ID }));
  await sendAndWait(rig, "/usage-limit please");
  okValue(await pick(rig, { harness: "claude" }));

  const ends = blocksOf(rig).flatMap((block) =>
    block.kind === "run_status" && block.reason === "usage_limit" ? [block] : [],
  );

  assert.equal(ends.length, 1);
  assert.equal(ends[0]?.account, PERSONAL_ID);
  assert.equal(summaryOf(rig).account_id, undefined);
});
