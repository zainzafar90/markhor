import assert from "node:assert/strict";
import { test } from "node:test";

import { uuidV7 } from "../api/uuid-v7.ts";
import { readAccountList } from "../contract/agent/account-contract.ts";
import { readLimitsReply } from "../contract/agent/usage-limits-contract.ts";
import { createMockApi } from "./mock-api.ts";
import { okValue, rejectionOf } from "./mock-assert.ts";
import { startChat } from "./mock-handoff-rig.ts";

function mock() {
  return createMockApi({ stepDelayMs: 1 });
}

test("the mock list reads through the real contract with two Claude accounts and one Codex", async () => {
  const listed = okValue(await mock().listAccounts(false));
  const again = readAccountList(JSON.parse(JSON.stringify(listed)));

  assert.deepEqual(
    again.accounts.map((account) => [account.harness, account.label]),
    [
      ["claude", "Work"],
      ["claude", "Personal"],
      ["codex", "Codex home"],
    ],
  );
});

test("a new account starts signed out in a folder of its own", async () => {
  const api = mock();
  const added = okValue(await api.addAccount({ harness: "pi", label: "Lab" }));

  assert.equal(added.account.sign_in, "signed_out");
  assert.match(added.account.folder, /accounts\/pi\//);
  assert.match(added.account.login_command, /^PI_CODING_AGENT_DIR='/);
});

test("an existing folder is kept as typed", async () => {
  const added = okValue(
    await mock().addAccount({ harness: "codex", label: "Lab", folder: "/srv/codex-lab" }),
  );

  assert.equal(added.account.folder, "/srv/codex-lab");
});

test("a second account with the same label for one agent is refused, any case", async () => {
  const refused = await mock().addAccount({ harness: "claude", label: "work" });

  assert.equal(rejectionOf(refused), "account_exists");
});

test("the same label on another agent is allowed", async () => {
  const added = await mock().addAccount({ harness: "codex", label: "Work" });

  assert.equal(added.kind, "ok");
});

test("a blank or over-long label is refused as invalid", async () => {
  const api = mock();

  assert.equal(rejectionOf(await api.addAccount({ harness: "claude", label: "  " })), "invalid");
  assert.equal(
    rejectionOf(await api.addAccount({ harness: "claude", label: "x".repeat(41) })),
    "invalid",
  );
});

test("an agent without a config variable cannot have accounts", async () => {
  const refused = await mock().addAccount({ harness: "opencode", label: "Lab" });

  assert.equal(rejectionOf(refused), "unsupported");
});

test("rename changes the label and refuses a clash with a sibling", async () => {
  const api = mock();
  const list = okValue(await api.listAccounts(false)).accounts;
  const work = list[0]?.account_id ?? assert.fail("no account");
  const renamed = okValue(await api.renameAccount(work, { label: "Team" }));

  assert.equal(renamed.account.label, "Team");
  assert.equal(rejectionOf(await api.renameAccount(work, { label: "Personal" })), "account_exists");
  assert.equal(rejectionOf(await api.renameAccount(uuidV7(), { label: "X" })), "not_found");
});

test("removing an account that no chat uses says where its folder stays", async () => {
  const api = mock();
  const list = okValue(await api.listAccounts(false)).accounts;
  const target = list[2] ?? assert.fail("no account");
  const removed = okValue(await api.removeAccount(target.account_id));

  assert.equal(removed.folder, target.folder);
  assert.equal(okValue(await api.listAccounts(false)).accounts.length, 2);
});

test("removing an account that active chats use is refused with the count", async () => {
  const rig = await startChat(0);
  const { api } = rig;
  const list = okValue(await api.listAccounts(false)).accounts;
  const work = list[0]?.account_id ?? assert.fail("no account");
  const chat = api.server.journal.conversations.get(rig.chat) ?? assert.fail("no chat");

  chat.account = work;

  const refused = await api.removeAccount(work);

  assert.equal(rejectionOf(refused), "account_in_use");
  assert.equal(
    refused.kind === "rejected" ? refused.error.message : "",
    "1 chat uses Work; archive it first",
  );
});

test("the usage reply carries one limits row per account, with Work near its cap", async () => {
  const reply = readLimitsReply(JSON.parse(JSON.stringify(okValue(await mock().getUsageLimits()))));
  const work = reply.accounts.find((account) => account.label === "Work");

  assert.equal(work?.latest?.windows[0]?.used_fraction, 0.92);
  assert.equal(reply.accounts.length, 3);
});
