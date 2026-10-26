import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { createDemoMac } from "./mock-demo-mac.ts";
import { createDemoMockApi } from "./mock-demo.ts";
import { okValue } from "./mock-assert.ts";
import { LOCAL, MAC, waitForState } from "./mock-transfer-rig.ts";
import { summarize } from "./mock-summary.ts";

const DEMO = { perf: false, empty: false, projects: 2 };

function demo() {
  const vps = createDemoMockApi(DEMO);
  const mac = createDemoMac(vps);

  vps.hub.stepMs = 1;

  return { vps, mac };
}

function chatNamed(api: ReturnType<typeof demo>["vps"], title: string): string {
  const found = summarize(api.server.journal).find((chat) => chat.title === title);

  assert.ok(found, `no chat named ${title}`);

  return found.conversation_id;
}

test("the demo's chat shows one matched folder, 3 files, 2 queued and 1 attachment", async () => {
  const { vps } = demo();
  const plan = okValue(
    await vps.previewMove({
      conversation_id: chatNamed(vps, "Fix the parser"),
      source: LOCAL,
      target: MAC,
    }),
  );

  assert.deepEqual(plan.refusals, []);
  assert.equal(plan.folder.state, "matched");
  assert.equal(plan.folder.state === "matched" && plan.folder.uncommitted_files, 3);
  assert.equal(plan.moves.queued, 2);
  assert.equal(plan.moves.attachments, 1);
});

test("the demo's second chat needs a push first, and the push clears it", async () => {
  const { vps } = demo();
  const chat = chatNamed(vps, "Retry the queue drain");
  const request = { conversation_id: chat, source: LOCAL, target: MAC };
  const before = okValue(await vps.previewMove(request));

  assert.deepEqual(
    before.refusals.map((refusal) => refusal.reason),
    ["branch_not_pushed"],
  );

  okValue(
    await vps.gitAction(chat, { action: "push", body: { confirmed: false, branch_off: false } }),
  );

  assert.deepEqual(okValue(await vps.previewMove(request)).refusals, []);
});

test("the demo move lands the chat on the mac with its queue paused", async () => {
  const { vps, mac } = demo();
  const started = okValue(
    await vps.startMove({
      transfer_id: uuidV7(),
      conversation_id: chatNamed(vps, "Fix the parser"),
      source: LOCAL,
      target: MAC,
    }),
  );
  const done = await waitForState(vps, started.transfer_id, ["committed"]);
  const arrived = summarize(mac.server.journal).find(
    (chat) => chat.conversation_id === done.target_conversation_id,
  );

  assert.equal(arrived?.queue_paused_reason, "moved from vps");
  assert.equal(arrived?.chat_move?.direction, "from");
});
