import assert from "node:assert/strict";
import { test } from "node:test";

import type { HttpCall } from "../api/http-call.ts";
import { createHttpAccountsApi } from "./accounts-api.ts";

type Seen = { method: string; path: string; body: unknown };

function recorder(): { call: HttpCall; seen: Seen[] } {
  const seen: Seen[] = [];
  const call: HttpCall = (method, path, _decode, body) => {
    seen.push({ method, path, body });

    return Promise.resolve({ kind: "unknown", reason: "recorded" });
  };

  return { call, seen };
}

test("rename is a PUT and remove a POST, since the server allows no PATCH or DELETE across origins", async () => {
  const { call, seen } = recorder();
  const api = createHttpAccountsApi(call);

  await api.renameAccount("a/1", { label: "Team" });
  await api.removeAccount("a/1");

  assert.deepEqual(seen, [
    { method: "PUT", path: "/v1/accounts/a%2F1", body: { label: "Team" } },
    { method: "POST", path: "/v1/accounts/a%2F1/remove", body: {} },
  ]);
});

test("a refresh asks the server to check every account's sign-in again, a plain read does not", async () => {
  const { call, seen } = recorder();
  const api = createHttpAccountsApi(call);

  await api.listAccounts(true);
  await api.listAccounts(false);

  assert.deepEqual(
    seen.map((entry) => entry.path),
    ["/v1/accounts?refresh=true", "/v1/accounts"],
  );
});

test("settling asks the server to hold the list until its background checks finish", async () => {
  const { call, seen } = recorder();
  const api = createHttpAccountsApi(call);

  await api.settleAccounts();

  assert.deepEqual(
    seen.map((entry) => entry.path),
    ["/v1/accounts?settled=true"],
  );
});
