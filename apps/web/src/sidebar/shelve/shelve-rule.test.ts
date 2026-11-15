import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { holdsOnDeck, shelvesWhenQuiet } from "./shelve-rule.ts";
import { shelveAfterMs, type ShelveAfter } from "./shelve-settings.ts";

type Vector = {
  name: string;
  quiet_minutes: number;
  status: "idle" | "running" | "needs_you";
  unread: boolean;
  pinned: boolean;
  kept: boolean;
  open_pr: boolean;
  after: ShelveAfter;
  keep_open_prs: boolean;
  shelved: boolean;
};

/* the phone core reads the same file */
const VECTOR_FILE = join(
  import.meta.dirname,
  "../../../../../crates/mobile-core/src/inbox/inbox-shelf-vectors.json",
);

const VECTORS = JSON.parse(readFileSync(VECTOR_FILE, "utf8")) as Vector[];

const NOW = Date.parse("2026-11-15T12:00:00Z");

function rowOf(vector: Vector): ChatRow {
  const needsYou = vector.status === "needs_you";

  return {
    id: "a",
    title: "a",
    status: vector.status === "needs_you" ? "needs_attention" : vector.status,
    attention: needsYou ? "approval" : null,
    lastActivityAt: new Date(NOW - vector.quiet_minutes * 60_000).toISOString(),
    known: true,
    unread: vector.unread,
    envKey: "mac",
    projectId: null,
    projectName: null,
    worktree: null,
    branch: null,
    pr: null,
    harness: "claude",
    pinned: vector.pinned,
    snoozed: false,
    ...(vector.open_pr ? { openPr: true } : {}),
  };
}

for (const vector of VECTORS) {
  test(`shelve vector: ${vector.name}`, () => {
    const rule = {
      afterMs: shelveAfterMs(vector.after),
      keepOpenPrs: vector.keep_open_prs,
      kept: new Set(vector.kept ? ["mac:a"] : []),
    };

    assert.equal(shelvesWhenQuiet(rowOf(vector), NOW, rule), vector.shelved);
  });
}

test("the vectors cover both outcomes", () => {
  assert.ok(VECTORS.length >= 19);
  assert.ok(VECTORS.some((vector) => vector.shelved));
  assert.ok(VECTORS.some((vector) => !vector.shelved));
});

test("pinned, kept and open-PR chats are held, and the PR hold follows the setting", () => {
  const base = rowOf({ ...VECTORS[0], status: "idle" } as Vector);
  const off = { afterMs: 1, keepOpenPrs: false, kept: new Set<string>() };

  assert.equal(holdsOnDeck(base, off), false);
  assert.equal(holdsOnDeck({ ...base, openPr: true }, off), false);
  assert.equal(holdsOnDeck({ ...base, openPr: true }, { ...off, keepOpenPrs: true }), true);
  assert.equal(holdsOnDeck({ ...base, pinned: true }, off), true);
  assert.equal(holdsOnDeck(base, { ...off, kept: new Set(["mac:a"]) }), true);
});
