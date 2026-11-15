import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import type { ShelfReply, ShelveAfter } from "../../contract/cache/shelf-contract.ts";
import { readConversationList } from "../../contract/conversation/conversation-contract.ts";
import { applyMark } from "../../conversations/chat-marks.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import { keptKey, keptMigration, shelfMigration } from "./shelve-sync.ts";

type Side = { after: ShelveAfter; keep_open_prs: boolean };

type Vector = {
  name: string;
  server: Side & { configured: boolean };
  local: Side;
  result: string;
};

/* the phone core reads the same file */
const VECTOR_FILE = join(
  import.meta.dirname,
  "../../../../../crates/mobile-core/src/inbox/shelf-migrate-vectors.json",
);

const VECTORS = JSON.parse(readFileSync(VECTOR_FILE, "utf8")) as Vector[];

const FIXTURE = join(
  import.meta.dirname,
  "../../../../../crates/contract/fixtures/conversation-list-keep-on-deck.json",
);

for (const vector of VECTORS) {
  test(`shelf migration vector: ${vector.name}`, () => {
    const server: ShelfReply = { environment_id: "e", ...vector.server };
    const local = { after: vector.local.after, keepOpenPrs: vector.local.keep_open_prs };

    assert.equal(shelfMigration(server, local), vector.result);
  });
}

test("the vectors cover all three outcomes", () => {
  assert.deepEqual(
    new Set(VECTORS.map((vector) => vector.result)),
    new Set(["nothing", "adopt_server", "push_local"]),
  );
});

test("only known chats the server has not marked are sent, and known ones are forgotten", () => {
  const rows = [
    { envKey: "mac", id: "fresh" },
    { envKey: "mac", id: "marked", keep: true },
    { envKey: "vps", id: "other" },
  ];
  const kept = new Set(["mac:fresh", "mac:marked", "mac:gone"]);
  const result = keptMigration(kept, rows);

  assert.deepEqual(result.push, [{ envKey: "mac", id: "fresh" }]);
  assert.deepEqual(result.handled, ["mac:fresh", "mac:marked"]);
  assert.equal(keptKey({ envKey: "mac", id: "fresh" }), "mac:fresh");
});

test("a summary's keep mark reaches its row, and only a true one does", () => {
  const list = readConversationList(JSON.parse(readFileSync(FIXTURE, "utf8")));
  const [kept] = list.conversations;

  assert.ok(kept);

  const env = {
    key: "mac",
    label: "mac",
    status: "online" as const,
    projects: [],
    moreProjects: false,
    chats: [kept, { ...kept, conversation_id: "b", marks: { ...kept.marks, keep_on_deck: false } }],
    worktrees: new Map(),
  };
  const rows = summaryRows(env, Date.now());

  assert.equal(rows[0]?.keep, true);
  assert.equal(rows[1]?.keep, undefined);
});

test("a keep mark applies to the row at once without touching the other marks", () => {
  const marks = { seen_seq: 3, pinned: true, snooze: null };
  const on = applyMark(marks, { mark: "keep_on_deck", keep_on_deck: true }, 9);

  assert.deepEqual(on, { ...marks, keep_on_deck: true });
  assert.deepEqual(applyMark(on, { mark: "keep_on_deck", keep_on_deck: false }, 9), {
    ...marks,
    keep_on_deck: false,
  });
});
