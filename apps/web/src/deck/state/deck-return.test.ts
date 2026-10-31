import assert from "node:assert/strict";
import { test } from "node:test";

import { chat, env, NOW, OLD } from "../../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import { buildDeck } from "./deck-model.ts";

test("summary rows carry due shelf times into Deck eligibility", () => {
  const due = {
    ...chat("due", null, OLD),
    marks: {
      seen_seq: 0,
      pinned: false,
      snooze: { after_seq: 0, until: new Date(NOW).toISOString() },
    },
  };
  const rows = summaryRows(env({ chats: [due] }), NOW);

  assert.equal(rows[0]?.snoozed, false);
  assert.deepEqual(
    buildDeck(rows, [], NOW).cards.map((row) => row.id),
    ["due"],
  );
});
