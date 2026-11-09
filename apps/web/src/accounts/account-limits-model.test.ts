import assert from "node:assert/strict";
import { test } from "node:test";

import type { AgentCliList } from "../contract/agent/agent-cli-contract.ts";
import type { AccountView } from "../contract/agent/account-contract.ts";
import type { AccountLimits, LimitsReply } from "../contract/agent/usage-limits-contract.ts";
import { cachedSignIn, limitChipLines, limitEndView } from "./account-limits-model.ts";

const WORK = "01920000-0000-7000-8000-00000000a001";
const PERSONAL = "01920000-0000-7000-8000-00000000a002";
const OLD = "01920000-0000-7000-8000-00000000a004";
const NOW = Date.parse("2026-10-26T12:00:00Z");

function account(id: string, label: string, signIn: AccountView["sign_in"]): AccountView {
  return {
    account_id: id,
    harness: "claude",
    label,
    folder: `/data/${id}`,
    created_at: "2026-10-26T08:00:00Z",
    sign_in: signIn,
    signed_in_as: null,
    checked_at: null,
    login_command: "x",
    chats: 0,
  };
}

function limits(id: string, label: string, used: number | null, resets: string): AccountLimits {
  return {
    account_id: id,
    harness: "claude",
    label,
    latest:
      used === null
        ? null
        : {
            harness: "claude",
            account_id: id,
            windows: [{ id: "five_hour", label: "5-hour", used_fraction: used, resets_at: resets }],
            plan: null,
            observed_at: "2026-10-26T11:59:00Z",
          },
  };
}

const REPLY: LimitsReply = {
  environment_id: "e",
  agents: [],
  accounts: [
    limits(WORK, "Work", 0.92, "2026-10-26T14:00:00Z"),
    limits(PERSONAL, "Personal", null, "2026-10-26T14:00:00Z"),
  ],
};

const ACCOUNTS = [account(WORK, "Work", "signed_in"), account(PERSONAL, "Personal", "signed_in")];

test("the chip line names the agent, the account, the percent and the reset", () => {
  const lines = limitChipLines(REPLY, NOW, "UTC");

  assert.equal(lines[0], "Claude Code · Work: 92% · resets 14:00");
});

test("an account with no reading yet is listed as not reported, never as 0%", () => {
  const lines = limitChipLines(REPLY, NOW, "UTC");

  assert.equal(lines[1], "Claude Code · Personal: not reported");
});

test("a reset that has passed is dropped so a stale reading is not shown as live", () => {
  const stale: LimitsReply = {
    ...REPLY,
    accounts: [limits(WORK, "Work", 0.92, "2026-10-26T10:00:00Z")],
  };

  assert.equal(limitChipLines(stale, NOW, "UTC")[0], "Claude Code · Work: 92%");
});

test("a rate-limit end on an account names it and its reset, and offers the other signed-in one", () => {
  const view = limitEndView({
    reason: "rate_limit",
    chat: { harness: "claude", account: WORK },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.deepEqual(view, {
    head: "Limit reached on Work · resets 14:00",
    options: [{ account: PERSONAL, text: "Switch to Personal" }],
  });
});

test("a usage-limit head leaves out the reset the resume button names", () => {
  const view = limitEndView({
    reason: "usage_limit",
    chat: { harness: "claude", account: WORK },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.equal(view?.head, "Limit reached on Work");
});

test("no Continue is offered when the other account is signed out or unknown", () => {
  const view = limitEndView({
    reason: "rate_limit",
    chat: { harness: "claude", account: WORK },
    accounts: [account(WORK, "Work", "signed_in"), account(PERSONAL, "Personal", "signed_out")],
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.deepEqual(view?.options, []);
  assert.equal(view?.head, "Limit reached on Work · resets 14:00");
});

test("a rate limit gets the same offer as a usage limit", () => {
  const view = limitEndView({
    reason: "rate_limit",
    chat: { harness: "claude", account: WORK },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.equal(view?.options.length, 1);
});

test("other end reasons show nothing, and so does an agent with no accounts", () => {
  const input = {
    chat: { harness: "claude", account: WORK },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  } as const;

  assert.equal(limitEndView({ ...input, reason: "overloaded" }), null);
  assert.equal(limitEndView({ ...input, reason: undefined }), null);
  assert.equal(limitEndView({ ...input, reason: "usage_limit", accounts: [] }), null);
});

test("a chat on Default names Default and may continue on any signed-in account", () => {
  const view = limitEndView({
    reason: "usage_limit",
    chat: { harness: "claude" },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.equal(view?.head, "Limit reached on Default");
  assert.deepEqual(
    view?.options.map((option) => option.text),
    ["Switch to Work", "Switch to Personal"],
  );
});

test("a chat on a named account may continue on Default when its native sign-in is ready", () => {
  const input = {
    reason: "usage_limit",
    chat: { harness: "claude", account: WORK },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  } as const;
  const signedIn = limitEndView({ ...input, nativeSignIn: "signed_in" });
  const signedOut = limitEndView({ ...input, nativeSignIn: "signed_out" });
  const unread = limitEndView({ ...input, nativeSignIn: undefined });

  assert.deepEqual(
    signedIn?.options.map((option) => option.text),
    ["Switch to Personal", "Switch to Default"],
  );
  assert.equal(signedIn?.options.at(-1)?.account, undefined);
  assert.equal(signedOut?.options.length, 1);
  assert.equal(unread?.options.length, 1);
});

test("a chat already on Default is not offered Default", () => {
  const view = limitEndView({
    reason: "usage_limit",
    chat: { harness: "claude" },
    accounts: ACCOUNTS,
    limits: REPLY,
    nativeSignIn: "signed_in",
  });

  assert.ok(!view?.options.some((option) => option.text === "Switch to Default"));
});

test("a chat whose account was removed is named as such, not as Default", () => {
  const view = limitEndView({
    reason: "usage_limit",
    chat: { harness: "claude", account: OLD },
    accounts: ACCOUNTS,
    limits: REPLY,
    timeZone: "UTC",
    now: NOW,
  });

  assert.equal(view?.head, "Limit reached on removed account");
});

test("a missing agents cache reads as no native sign-in, so Default is not offered", () => {
  const list = {
    environment_id: "env",
    agents: [{ harness: "claude", sign_in: "signed_in" }],
  } as unknown as AgentCliList;

  assert.equal(cachedSignIn(undefined, "claude"), undefined);
  assert.equal(cachedSignIn(list, "codex"), undefined);
  assert.equal(cachedSignIn(list, "claude"), "signed_in");
});
