import assert from "node:assert/strict";
import { test } from "node:test";

import type { AccountView } from "../contract/agent/account-contract.ts";
import type { PendingSwitch } from "../contract/transfer/handoff-contract.ts";
import { accountName } from "./handoff-agent-label.ts";
import { agentChoices } from "./handoff-choices.ts";
import { chipView } from "./handoff-chip-view.ts";
import { dividerText } from "./handoff-divider-text.ts";
import { switchItems, type PickTarget } from "./handoff-picker-items.ts";

const WORK = "01920000-0000-7000-8000-00000000a001";
const PERSONAL = "01920000-0000-7000-8000-00000000a002";

function account(id: string, harness: AccountView["harness"], label: string): AccountView {
  return {
    account_id: id,
    harness,
    label,
    folder: `/data/${id}`,
    created_at: "2026-10-26T08:00:00Z",
    sign_in: "signed_in",
    signed_in_as: null,
    checked_at: null,
    login_command: "x",
    chats: 0,
  };
}

const ACCOUNTS = [account(WORK, "claude", "Work"), account(PERSONAL, "claude", "Personal")];

const PENDING: PendingSwitch = {
  from: { harness: "claude", model: "opus", account: WORK },
  from_controls: { permission_mode: "auto", plan: "on", effort: "high" },
  kind: "switched",
  resumes: false,
};

function choices(accounts: readonly AccountView[]) {
  return agentChoices({
    harnesses: ["claude", "codex"],
    acpAgents: [],
    models: {},
    accounts,
  });
}

test("with no accounts the picker lists each agent exactly as it did before accounts", () => {
  assert.deepEqual(
    choices([]).map((choice) => [choice.harness, choice.account, choice.label]),
    [
      ["claude", undefined, "Claude Code"],
      ["codex", undefined, "Codex"],
    ],
  );
});

test("an agent with accounts lists Default first, then each account, and others stay single", () => {
  assert.deepEqual(
    choices(ACCOUNTS).map((choice) => [choice.harness, choice.account, choice.label]),
    [
      ["claude", undefined, "Claude Code · Default"],
      ["claude", WORK, "Claude Code · Work"],
      ["claude", PERSONAL, "Claude Code · Personal"],
      ["codex", undefined, "Codex"],
    ],
  );
});

test("account rows carry no model rows, so the menu does not multiply by accounts", () => {
  const [, work] = choices(ACCOUNTS);

  assert.deepEqual(work?.models, []);
});

function rows(current: { account?: string }) {
  const picked: PickTarget[] = [];
  const items = switchItems({
    current: { harness: "claude", model: "opus", ...current },
    pendingFrom: null,
    agents: choices(ACCOUNTS),
    reason: null,
    modeBlock: () => null,
    pick: (target) => picked.push(target),
  });

  return { items, picked };
}

test("picking the Default account sends no account field, so the server reads it as Default", () => {
  const { items, picked } = rows({ account: WORK });

  items.find((item) => item.id === `agent:claude`)?.run();

  assert.deepEqual(picked, [{ harness: "claude", fresh: false }]);
  assert.equal("account" in (picked[0] ?? {}), false);
});

test("picking another account sends that account's id in the same chat", () => {
  const { items, picked } = rows({});

  items.find((item) => item.id === `agent:claude#${PERSONAL}`)?.run();

  assert.deepEqual(picked, [{ harness: "claude", account: PERSONAL, fresh: false }]);
});

test("the account the chat is on is checked and offers a fresh session, not a switch", () => {
  const { items } = rows({ account: WORK });
  const work = items.find((item) => item.id === `agent:claude#${WORK}`);

  assert.equal(work?.checked, true);
  assert.equal(items.find((item) => item.id === "agent:claude")?.checked, false);
  assert.ok(items.some((item) => item.id === "fresh"));
});

test("undo of a pending switch is offered on the account the chat came from", () => {
  const picked: PickTarget[] = [];
  const items = switchItems({
    current: { harness: "claude", model: "opus", account: PERSONAL },
    pendingFrom: PENDING.from,
    agents: choices(ACCOUNTS),
    reason: null,
    modeBlock: () => null,
    pick: (target) => picked.push(target),
  });
  const back = items.find((item) => item.id === `agent:claude#${WORK}`);

  assert.equal(back?.hint, "Undo the switch");
});

test("the name is the agent and its account, and a missing account is not shown as Default", () => {
  assert.equal(accountName({ harness: "claude", account: WORK }, [], ACCOUNTS), "Claude · Work");
  assert.equal(accountName({ harness: "claude" }, [], ACCOUNTS), "Claude");
  assert.equal(
    accountName({ harness: "claude", account: "gone" }, [], ACCOUNTS),
    "Claude · removed account",
  );
});

test("the divider names the account by the label saved with the switch", () => {
  const text = dividerText(
    {
      agent: "claude",
      account: "Personal",
      model: "opus",
      switch_kind: "switched",
      brief_tokens: null,
      brief_blob_id: null,
    },
    [],
  );

  assert.equal(text.title, "Switched to Claude · Personal · opus");
});

test("the divider is unchanged for the Default account", () => {
  const text = dividerText(
    {
      agent: "claude",
      model: "opus",
      switch_kind: "switched",
      brief_tokens: null,
      brief_blob_id: null,
    },
    [],
  );

  assert.equal(text.title, "Switched to Claude · opus");
});

test("the chip names the account the chat is switching to", () => {
  const view = chipView({
    target: { harness: "claude", model: "opus", account: PERSONAL },
    pending: PENDING,
    preview: { kind: "loading" },
    acpAgents: [],
    accounts: ACCOUNTS,
  });

  assert.equal(view.label, "Switching to Claude · Personal · reading the brief…");
});
