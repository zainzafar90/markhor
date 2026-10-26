import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "./mock-api.ts";

async function rig() {
  const api = createMockApi({ stepDelayMs: 1 });
  const created = await api.createConversation({
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    title: "Edit",
    cwd: "/work/site",
    harness: "claude",
    project_id: null,
    mode: null,
  });

  assert.equal(created.kind, "ok", JSON.stringify(created));

  const chat = created.kind === "ok" ? created.value.conversation_id : "";

  return { api, chat };
}

test("a file in the chat folder reads editable with a hash", async () => {
  const { api, chat } = await rig();
  const read = await api.readFile(chat, "src/app.ts");

  assert.equal(read.kind, "ok");
  assert.equal(read.kind === "ok" ? read.value.edit.kind : null, "editable");
  assert.match(read.kind === "ok" ? (read.value.exact?.hash ?? "") : "", /^[0-9a-f]{64}$/);
});

test("saving with the opened hash lands and the next read shows the new text", async () => {
  const { api, chat } = await rig();
  const first = await api.readFile(chat, "src/app.ts");
  const hash = first.kind === "ok" ? (first.value.exact?.hash ?? "") : "";
  const saved = await api.writeFile(chat, {
    path: "src/app.ts",
    text: "changed\n",
    expected_hash: hash,
    overwrite_confirmed: false,
  });
  const again = await api.readFile(chat, "src/app.ts");

  assert.equal(saved.kind, "ok");
  assert.equal(again.kind === "ok" ? again.value.text : null, "changed\n");
});

test("a stale hash is a file_conflict until the overwrite is confirmed", async () => {
  const { api, chat } = await rig();
  const request = {
    path: "src/app.ts",
    text: "mine\n",
    expected_hash: "a".repeat(64),
    overwrite_confirmed: false,
  };
  const refused = await api.writeFile(chat, request);
  const forced = await api.writeFile(chat, { ...request, overwrite_confirmed: true });

  assert.equal(refused.kind === "rejected" ? refused.error.error : null, "file_conflict");
  assert.equal(forced.kind, "ok");
});

test("turning edits off makes reads read-only and saves refuse", async () => {
  const { api, chat } = await rig();

  await api.setFileEdits({ enabled: false });

  const read = await api.readFile(chat, "src/app.ts");
  const saved = await api.writeFile(chat, {
    path: "src/app.ts",
    text: "x",
    expected_hash: "a".repeat(64),
    overwrite_confirmed: true,
  });

  assert.deepEqual(read.kind === "ok" ? read.value.edit : null, {
    kind: "read_only",
    reason: "edits_disabled",
  });
  assert.equal(saved.kind === "rejected" ? saved.error.error : null, "unsupported");
});
