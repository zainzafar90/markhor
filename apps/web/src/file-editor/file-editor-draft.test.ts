import assert from "node:assert/strict";
import { test } from "node:test";

import {
  draftKey,
  draftOffer,
  keepDraft,
  type Draft,
  type DraftPort,
} from "./file-editor-draft.ts";

function memory(): DraftPort & { held: Map<string, Draft> } {
  const held = new Map<string, Draft>();

  return {
    held,
    keys: async () => [...held.keys()],
    read: async (key) => held.get(key) ?? null,
    write: async (key, draft) => {
      held.set(key, draft);
    },
    remove: async (key) => {
      held.delete(key);
    },
  };
}

const BASE = { text: "one\n", hash: "a".repeat(64) };
const KEY = draftKey("env", "chat", "src/a.ts");

test("a draft key names the server, the chat and the path", () => {
  assert.notEqual(KEY, draftKey("env", "chat", "src/b.ts"));
  assert.notEqual(KEY, draftKey("env", "other", "src/a.ts"));
  assert.notEqual(KEY, draftKey("other", "chat", "src/a.ts"));
});

test("unsaved text is kept and a clean editor removes the stored draft", async () => {
  const port = memory();

  await keepDraft(port, KEY, { text: "two\n", baseHash: BASE.hash, savedAt: 5 }, BASE, false);
  assert.equal(port.held.get(KEY)?.text, "two\n");

  await keepDraft(port, KEY, { text: BASE.text, baseHash: BASE.hash, savedAt: 6 }, BASE, true);
  assert.equal(port.held.has(KEY), false);
});

test("a clean editor that never wrote leaves another tab's draft alone", async () => {
  const port = memory();
  const theirs: Draft = { text: "two\n", baseHash: BASE.hash, savedAt: 5 };

  port.held.set(KEY, theirs);
  await keepDraft(port, KEY, { text: BASE.text, baseHash: BASE.hash, savedAt: 6 }, BASE, false);

  assert.deepEqual(port.held.get(KEY), theirs);
});

test("a stored draft that differs from disk is offered", () => {
  const draft: Draft = { text: "two\n", baseHash: BASE.hash, savedAt: 5 };

  assert.deepEqual(draftOffer(draft, BASE), { draft, fileChanged: false });
});

test("a draft made against an older disk version says the file changed since", () => {
  const draft: Draft = { text: "two\n", baseHash: "b".repeat(64), savedAt: 5 };

  assert.equal(draftOffer(draft, BASE)?.fileChanged, true);
});

test("a draft equal to disk, or none, offers nothing", () => {
  assert.equal(draftOffer({ text: BASE.text, baseHash: "b".repeat(64), savedAt: 5 }, BASE), null);
  assert.equal(draftOffer(null, BASE), null);
});
