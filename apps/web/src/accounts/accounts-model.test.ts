import assert from "node:assert/strict";
import { test } from "node:test";

import type { AccountView } from "../contract/agent/account-contract.ts";
import {
  accountSignInPlan,
  accountsOf,
  chatsLine,
  foldersLine,
  signInLabel,
  signInTone,
} from "./accounts-model.ts";

function account(patch: Partial<AccountView>): AccountView {
  return {
    account_id: "01920000-0000-7000-8000-00000000a001",
    harness: "claude",
    label: "Work",
    folder: "/data/accounts/claude/a001",
    created_at: "2026-10-26T08:00:00Z",
    sign_in: "signed_in",
    signed_in_as: "work@example.com",
    checked_at: "2026-10-26T08:01:00Z",
    login_command: "CLAUDE_CONFIG_DIR='/data/accounts/claude/a001' claude auth login",
    chats: 0,
    ...patch,
  };
}

test("a signed-in account shows the label the CLI printed, never a guess", () => {
  assert.equal(signInLabel(account({})), "Signed in as work@example.com");
  assert.equal(signInLabel(account({ signed_in_as: null })), "Signed in");
});

test("signed out and unknown stay distinct so an unanswered probe is not called signed out", () => {
  assert.equal(signInLabel(account({ sign_in: "signed_out", signed_in_as: null })), "Signed out");
  assert.equal(signInLabel(account({ sign_in: "unknown", signed_in_as: null })), "Unknown");
  assert.equal(signInTone("signed_in"), "ok");
  assert.equal(signInTone("signed_out"), "warn");
  assert.equal(signInTone("unknown"), "muted");
});

test("the chat count reads in plain words for none, one and many", () => {
  assert.equal(chatsLine(0), "No chats");
  assert.equal(chatsLine(1), "1 chat");
  assert.equal(chatsLine(4), "4 chats");
});

test("accounts are listed per agent so one agent's picker never offers another's", () => {
  const list = [
    account({ account_id: "a", label: "Work" }),
    account({ account_id: "b", harness: "codex", label: "Home" }),
  ];

  assert.deepEqual(
    accountsOf(list, "claude").map((each) => each.label),
    ["Work"],
  );
  assert.deepEqual(accountsOf(list, "pi"), []);
});

test("sign in types the account's own command, with its folder variable, into the terminal", () => {
  const plan = accountSignInPlan(
    account({ sign_in: "signed_out", signed_in_as: null }),
    "allowed",
    "chat-1",
  );

  assert.deepEqual(plan, {
    kind: "terminal",
    chatId: "chat-1",
    command: "CLAUDE_CONFIG_DIR='/data/accounts/claude/a001' claude auth login",
  });
});

test("a signed-in account offers no sign in, and an off terminal says why", () => {
  assert.deepEqual(accountSignInPlan(account({}), "allowed", "chat-1"), { kind: "none" });

  const off = accountSignInPlan(account({ sign_in: "signed_out" }), "device_off", "chat-1");

  assert.equal(off.kind, "host");
});

test("folders found without a row are named, so a crash leaves nothing hidden", () => {
  assert.equal(
    foldersLine({ harness: "pi", folder: "/data/accounts/pi/x" }),
    "Found, not added: /data/accounts/pi/x",
  );
});
