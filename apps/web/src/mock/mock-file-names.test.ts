import assert from "node:assert/strict";
import { test } from "node:test";

import { createMockApi } from "./mock-api.ts";

async function rig() {
  const api = createMockApi({ stepDelayMs: 1 });
  const created = await api.createConversation({
    conversation_id: "01920000-0000-7000-8000-00000000c001",
    title: "Names",
    cwd: "/work/site",
    harness: "claude",
    project_id: null,
    mode: null,
  });

  assert.equal(created.kind, "ok", JSON.stringify(created));

  const chat = created.kind === "ok" ? created.value.conversation_id : "";

  return { api, chat };
}

async function listed(api: Awaited<ReturnType<typeof rig>>["api"], chat: string) {
  const listing = await api.listFiles(chat);

  return listing.kind === "ok" ? listing.value.files : [];
}

test("a new file shows in the list, empty, and never replaces one", async () => {
  const { api, chat } = await rig();
  const made = await api.createFile(chat, { path: "docs.md" });
  const again = await api.createFile(chat, { path: "docs.md" });
  const read = await api.readFile(chat, "docs.md");

  assert.equal(made.kind, "ok");
  assert.equal(again.kind === "rejected" ? again.error.error : null, "path_exists");
  assert.equal(read.kind === "ok" ? read.value.text : null, "");
  assert.ok((await listed(api, chat)).includes("docs.md"));
});

test("a rename moves the name and the text and never replaces a file", async () => {
  const { api, chat } = await rig();

  await api.createFile(chat, { path: "one.md" });
  await api.createFile(chat, { path: "two.md" });

  const blocked = await api.renameFile(chat, { from: "one.md", to: "two.md" });
  const moved = await api.renameFile(chat, { from: "one.md", to: "three.md" });
  const gone = await api.renameFile(chat, { from: "one.md", to: "four.md" });
  const names = await listed(api, chat);

  assert.equal(blocked.kind === "rejected" ? blocked.error.error : null, "path_exists");
  assert.equal(moved.kind, "ok");
  assert.equal(gone.kind === "rejected" ? gone.error.error : null, "path_not_found");
  assert.ok(names.includes("three.md") && !names.includes("one.md"));
});

test("turning edits off refuses create and rename", async () => {
  const { api, chat } = await rig();

  await api.setFileEdits({ enabled: false });

  const made = await api.createFile(chat, { path: "x.md" });
  const moved = await api.renameFile(chat, { from: "notes.md", to: "y.md" });

  assert.equal(made.kind === "rejected" ? made.error.error : null, "unsupported");
  assert.equal(moved.kind === "rejected" ? moved.error.error : null, "unsupported");
});
