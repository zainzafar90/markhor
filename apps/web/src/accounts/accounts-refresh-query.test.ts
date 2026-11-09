import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../api/api-result.ts";
import { createAppSession } from "../app/app-session.ts";
import type { AccountList, AccountView } from "../contract/agent/account-contract.ts";
import { readEvent } from "../contract/run/event-contract.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import type { SignInState } from "../contract/agent/agent-cli-contract.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { manualClock, memoryStorage } from "../send/send-test-kit.ts";
import { accountsQuery, refreshAccounts } from "./accounts-queries.ts";

function noop(): void {}

function listOf(signIn: SignInState): ApiResult<AccountList> {
  const account: AccountView = {
    account_id: "a1",
    harness: "claude",
    label: "One",
    folder: "/accounts/one",
    created_at: "2026-11-09T00:00:00.000Z",
    sign_in: signIn,
    signed_in_as: null,
    checked_at: null,
    login_command: "claude",
    chats: 0,
  };

  return {
    kind: "ok",
    status: 200,
    value: { environment_id: "env", accounts: [account], found: [] },
  };
}

test("a post-login refresh cannot join an older cached-status request", async () => {
  const calls: boolean[] = [];
  const reply: ApiResult<AccountList> = {
    kind: "ok",
    status: 200,
    value: { environment_id: "env", accounts: [], found: [] },
  };
  let finish: (reply: ApiResult<AccountList>) => void = noop;
  const session = createAppSession({
    environment: { key: "env", label: "Here", current: true },
    api: {
      ...createMockApi({ stepDelayMs: 1 }),
      listAccounts(refresh) {
        calls.push(refresh);

        return refresh
          ? Promise.resolve(reply)
          : new Promise((resolve) => {
              finish = resolve;
            });
      },
    },
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged() {},
    onUnauthorized() {},
  });
  const client = new QueryClient();
  const reading = client.fetchQuery(accountsQuery(session)).catch(() => undefined);
  const refreshing = refreshAccounts(session, client);

  await new Promise<void>((resolve) => setImmediate(resolve));

  try {
    assert.deepEqual(calls, [false, true]);
  } finally {
    finish(reply);
    await Promise.all([reading, refreshing]);
    client.clear();
    session.dispose();
  }
});

test("a list with unknown rows is settled once and the answer replaces it", async () => {
  const calls: string[] = [];
  const session = createAppSession({
    environment: { key: "env", label: "Here", current: true },
    api: {
      ...createMockApi({ stepDelayMs: 1 }),
      listAccounts() {
        calls.push("list");

        return Promise.resolve(listOf("unknown"));
      },
      async settleAccounts() {
        calls.push("settle");
        await new Promise<void>((resolve) => setTimeout(resolve, 5));

        return listOf("signed_in");
      },
    },
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged() {},
    onUnauthorized() {},
  });
  const client = new QueryClient();
  const options = accountsQuery(session);

  try {
    await client.fetchQuery(options);
    await new Promise<void>((resolve) => setTimeout(resolve, 30));

    assert.deepEqual(calls, ["list", "settle"]);
    assert.equal(
      client.getQueryData<AccountList>(options.queryKey ?? [])?.accounts[0]?.sign_in,
      "signed_in",
    );
  } finally {
    client.clear();
    session.dispose();
  }
});

test("a settled answer lands after a refetch over an equal cached list", async () => {
  const session = createAppSession({
    environment: { key: "env", label: "Here", current: true },
    api: {
      ...createMockApi({ stepDelayMs: 1 }),
      listAccounts: () => Promise.resolve(listOf("unknown")),
      async settleAccounts() {
        await new Promise<void>((resolve) => setTimeout(resolve, 5));

        return listOf("signed_in");
      },
    },
    storage: memoryStorage(),
    clock: manualClock(),
    onConversationsChanged() {},
    onUnauthorized() {},
  });
  const client = new QueryClient();
  const options = { ...accountsQuery(session), staleTime: 0 };
  const key = options.queryKey ?? [];
  const cached = listOf("unknown");

  try {
    client.setQueryData(key, cached.kind === "ok" ? cached.value : undefined);
    await client.fetchQuery(options);
    await new Promise<void>((resolve) => setTimeout(resolve, 30));

    assert.equal(client.getQueryData<AccountList>(key)?.accounts[0]?.sign_in, "signed_in");
  } finally {
    client.clear();
    session.dispose();
  }
});

test("an accounts.changed event re-reads only the accounts list", () => {
  const event = readEvent({
    environment_id: "01920000-0000-7000-8000-00000000e001",
    journal_generation: 1,
    seq: 61,
    conversation_id: null,
    run_id: null,
    command_id: null,
    at: "2026-10-24T03:00:00Z",
    type: "accounts.changed",
    data: {},
  });

  assert.deepEqual(
    staleKeys("vps", event).map((key) => key.join("/")),
    ["env/vps/accounts"],
  );
});
