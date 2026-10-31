import assert from "node:assert/strict";
import { test } from "node:test";

import { readPreviewServers } from "../contract/workspace/preview-contract.ts";
import { createMockApi } from "./mock-api.ts";

const CHAT = "01920000-0000-7000-8000-00000000c001";

async function rig() {
  const api = createMockApi({ stepDelayMs: 1 });
  const created = await api.createConversation({
    conversation_id: CHAT,
    title: "Preview",
    cwd: "/work/site",
    harness: "claude",
    project_id: null,
    mode: null,
  });

  assert.equal(created.kind, "ok", JSON.stringify(created));

  return api;
}

test("the demo chat lists its two dev servers", async () => {
  const api = await rig();
  const listed = await api.listPreviewServers(CHAT);

  assert.equal(listed.kind, "ok");
  assert.deepEqual(
    listed.kind === "ok" ? listed.value.servers.map((each) => each.port) : [],
    [5173, 3000],
  );
  assert.doesNotThrow(() => (listed.kind === "ok" ? readPreviewServers(listed.value) : null));
});

test("a listed server opens, signs in with a ticket and closes", async () => {
  const api = await rig();
  const opened = await api.openPreview(CHAT, { port: 5173, confirmed: false });

  assert.equal(opened.kind === "ok" ? opened.status : 0, 201);

  const slot = opened.kind === "ok" ? opened.value.slot.slot : -1;
  const ticket = await api.previewTicket(CHAT, slot, { path: "/" });
  const closed = await api.closePreview(CHAT, slot);
  const again = await api.closePreview(CHAT, slot);

  assert.match(ticket.kind === "ok" ? ticket.value.enter_path : "", /^\/__markhor\/enter\?ticket=/);
  assert.equal(closed.kind, "ok");
  assert.equal(again.kind === "rejected" ? again.error.error : null, "not_found");
});

test("a server Markhor did not start needs a confirmation and a silent port is not found", async () => {
  const api = await rig();
  const asked = await api.openPreview(CHAT, { port: 8080, confirmed: false });
  const allowed = await api.openPreview(CHAT, { port: 8080, confirmed: true });
  const silent = await api.openPreview(CHAT, { port: 9999, confirmed: true });

  assert.equal(asked.kind === "rejected" ? asked.error.error : null, "confirm_required");
  assert.equal(allowed.kind, "ok");
  assert.equal(silent.kind === "rejected" ? silent.error.error : null, "not_found");
});

test("opening the same server twice gives back the same slot", async () => {
  const api = await rig();
  const first = await api.openPreview(CHAT, { port: 5173, confirmed: false });
  const second = await api.openPreview(CHAT, { port: 5173, confirmed: false });
  const slots = await api.listPreviewSlots(CHAT);

  assert.equal(second.kind === "ok" ? second.value.replayed : false, true);
  assert.equal(second.kind === "ok" ? second.status : 0, 200);
  assert.deepEqual(
    first.kind === "ok" ? first.value.slot : null,
    second.kind === "ok" ? second.value.slot : undefined,
  );
  assert.equal(slots.kind === "ok" ? slots.value.slots.length : 0, 1);
});
