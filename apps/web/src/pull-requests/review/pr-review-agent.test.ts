import assert from "node:assert/strict";
import { test } from "node:test";

import { patchLines } from "../../git/diff-patch.ts";
import { MAX_COMMENTS } from "../../reply-comments/reply-comment-format.ts";
import { createTrayStore, type TrayStorage } from "../../reply-comments/reply-comment-store.ts";
import { agentComment } from "./pr-review-agent.ts";

const lines = patchLines(
  ["@@ -10,3 +10,4 @@", " keep", "-old", "+new", "+extra", " tail"].join("\n"),
);

function memory(): TrayStorage {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

test("add to agent quotes the lines as path:from-to, the shape a turn-diff comment has", () => {
  const item = agentComment({ id: "a", lines, a: 1, b: 4, path: "src/a.ts", text: " why? " });

  assert.deepEqual(item, {
    id: "a",
    quote: "  keep\n- old\n+ new\n+ extra",
    comment: "why?",
    source: { path: "src/a.ts", from: 10, to: 12 },
  });
});

test("a header-only pick gives no agent comment", () => {
  assert.equal(agentComment({ id: "a", lines, a: 0, b: 0, path: "x", text: "" }), null);
});

test("an agent comment lands after the items already in the tray, in order", async () => {
  const tray = createTrayStore(memory());
  const earlier = { id: "e", quote: "reply text", comment: "", source: null };
  const mine = agentComment({ id: "m", lines, a: 3, b: 3, path: "src/a.ts", text: "" });

  assert.ok(mine !== null);
  await tray.add("chat", earlier);
  assert.deepEqual(await tray.add("chat", mine), { kind: "added" });
  assert.deepEqual(
    tray.read("chat").map((item) => item.id),
    ["e", "m"],
  );
});

test("a full tray refuses the comment with the tray's own message", async () => {
  const tray = createTrayStore(memory());

  for (let at = 0; at < MAX_COMMENTS; at += 1) {
    await tray.add("chat", { id: `i${at}`, quote: `q${at}`, comment: "", source: null });
  }

  const mine = agentComment({ id: "m", lines, a: 3, b: 3, path: "src/a.ts", text: "" });

  assert.ok(mine !== null);
  assert.equal((await tray.add("chat", mine)).kind, "full");
});
