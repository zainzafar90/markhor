import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../api/markhor-api.ts";
import { createAppSession } from "../app/app-session.ts";
import type { AccountList } from "../contract/agent/account-contract.ts";
import { createMockApi } from "../mock/mock-api.ts";
import { manualClock, memoryStorage } from "../send/send-test-kit.ts";
import { accountsQuery, refreshAccounts } from "./accounts-queries.ts";

function noop(): void {}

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
