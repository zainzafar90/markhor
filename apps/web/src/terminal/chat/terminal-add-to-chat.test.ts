import assert from "node:assert/strict";
import { test } from "node:test";

import type { ReplyComment } from "../../reply-comments/reply-comment-format.ts";
import { addTerminalSelection, type TerminalTray } from "./terminal-add-to-chat.ts";

function rig(result: Awaited<ReturnType<TerminalTray["add"]>> = { kind: "added" }) {
  const added: Array<[string, ReplyComment]> = [];
  const tray: TerminalTray = {
    add(conversationId, item) {
      added.push([conversationId, item]);

      return Promise.resolve(result);
    },
  };

  return { added, deps: { tray, newId: () => "t1" } };
}

const SELECTION = { conversationId: "c1", label: "Shell 2", rows: { from: 4, to: 6 } };

test("a selection goes to the tray as a typed terminal item, not into the draft text", async () => {
  const { added, deps } = rig();
  const outcome = await addTerminalSelection(deps, { ...SELECTION, raw: "npm test\nFAIL" });

  assert.deepEqual(outcome, { kind: "added" });
  assert.deepEqual(added, [
    [
      "c1",
      {
        id: "t1",
        quote: "npm test\nFAIL",
        comment: "",
        source: null,
        terminal: { label: "Shell 2", from: 4, to: 6 },
      },
    ],
  ]);
});

test("nothing selected says so and adds nothing", async () => {
  const { added, deps } = rig();
  const outcome = await addTerminalSelection(deps, { ...SELECTION, raw: "  " });

  assert.equal(outcome.kind, "refused");
  assert.deepEqual(added, []);
});

test("a selection without a known position is refused, not guessed", async () => {
  const { added, deps } = rig();
  const outcome = await addTerminalSelection(deps, { ...SELECTION, rows: null, raw: "ls" });

  assert.equal(outcome.kind, "refused");
  assert.deepEqual(added, []);
});

test("a full tray and an unsaved tray each give their own message", async () => {
  const full = rig({ kind: "full", message: "Send these first" });
  const unsaved = rig({ kind: "unsaved", message: "This browser could not save the comment." });

  assert.deepEqual(await addTerminalSelection(full.deps, { ...SELECTION, raw: "ls" }), {
    kind: "refused",
    message: "Send these first",
  });
  assert.deepEqual(await addTerminalSelection(unsaved.deps, { ...SELECTION, raw: "ls" }), {
    kind: "refused",
    message: "This browser could not save the comment.",
  });
});
