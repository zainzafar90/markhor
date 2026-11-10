import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { selectedKnownRow } from "./use-chat-mark-hotkeys.ts";

const row = (id: string, known: boolean): ChatRow => ({ id, known }) as ChatRow;

test("the selected chat is found only once the server knows it", () => {
  const rows = [row("a", true), row("b", false)];

  assert.equal(selectedKnownRow(rows, "a")?.id, "a");
  assert.equal(selectedKnownRow(rows, "b"), null);
  assert.equal(selectedKnownRow(rows, null), null);
  assert.equal(selectedKnownRow(rows, "zzz"), null);
});
