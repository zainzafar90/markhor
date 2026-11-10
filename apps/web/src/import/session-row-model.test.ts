import assert from "node:assert/strict";
import { test } from "node:test";

import type { SessionRow } from "../contract/transfer/session-import-contract.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import {
  accountNote,
  formatSize,
  importableHarnesses,
  pastedSessionId,
  rowState,
  skippedLine,
} from "./session-row-model.ts";

const ROW: SessionRow = {
  native_session_id: "0195d1c6-3b3a-7c12-9f00-0000000000aa",
  title: "Fix the login test",
  preview: "Fix the login test",
  modified_ms: 0,
  size_bytes: 2048,
  maybe_open: false,
  readiness: { state: "ready" },
  conversation_id: null,
  account: "Work",
};

test("a row already in Markhor opens its chat, a bad file is greyed with its reason", () => {
  const chat = "01920000-0000-7000-8000-00000000c001";

  assert.deepEqual(rowState(ROW), { kind: "ready" });
  assert.deepEqual(rowState({ ...ROW, conversation_id: chat }), {
    kind: "in_markhor",
    conversationId: chat,
  });
  assert.deepEqual(rowState({ ...ROW, readiness: { state: "unreadable", reason: "bad" } }), {
    kind: "greyed",
    reason: "bad",
  });
});

test("only Claude Code, Codex and OpenCode sessions can be imported", () => {
  assert.deepEqual(importableHarnesses(["opencode", "codex", "pi", "claude"]), [
    "claude",
    "codex",
    "opencode",
  ]);
  assert.deepEqual(importableHarnesses(["pi"]), []);
});

test("sizes read in B, KB and MB", () => {
  assert.equal(formatSize(512), "512 B");
  assert.equal(formatSize(2048), "2 KB");
  assert.equal(formatSize(100 * 1024 * 1024), "100.0 MB");
});

test("a pasted id is trimmed and must be a UUID", () => {
  assert.equal(pastedSessionId("  0195D1C6-3B3A-7C12-9F00-0000000000AA \n"), ROW.native_session_id);
  assert.equal(pastedSessionId("../etc/passwd"), null);
});

test("the header line says how many messages stayed behind", () => {
  assert.equal(
    skippedLine(299),
    "Earlier history stays in the agent's own session. 299 messages not shown.",
  );
  assert.equal(skippedLine(0), "The whole session is shown.");
});

test("an account label shows only when the agent has an added account", () => {
  const work = { harness: "claude", label: "Work" } as AccountView;

  assert.equal(accountNote(ROW, "claude", []), null);
  assert.equal(accountNote(ROW, "claude", [{ ...work, harness: "codex" }]), null);
  assert.equal(accountNote(ROW, "claude", [work]), "Work");
  assert.equal(accountNote({ ...ROW, account: null }, "claude", [work]), null);
});
