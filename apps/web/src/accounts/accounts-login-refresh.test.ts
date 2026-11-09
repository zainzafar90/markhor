import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { TerminalInfo } from "../contract/workspace/terminal-contract.ts";
import { terminalListKey } from "../terminal/terminal-queries.ts";
import { watchAccountLogin } from "./accounts-login-refresh.ts";

const TERMINAL: TerminalInfo = {
  terminal_id: "login",
  conversation_id: "chat",
  cols: 80,
  rows: 24,
  busy: false,
  started_at: "2026-10-29T00:00:00Z",
  ended: null,
  viewers: 0,
};

const CONNECTION = { streamTerminal: () => () => undefined, reportUnauthorized() {} };

test("closing a login terminal refreshes accounts once after the card unmounts", () => {
  const client = new QueryClient();
  const key = terminalListKey("env", "chat");
  let refreshes = 0;

  client.setQueryData(key, [TERMINAL]);
  watchAccountLogin(
    client,
    "env",
    "chat",
    "login",
    () => {
      refreshes += 1;
    },
    CONNECTION,
  );
  client.setQueryData(key, []);
  client.setQueryData(key, []);

  assert.equal(refreshes, 1);
  client.clear();
});

test("an exited login shell refreshes without waiting for its tab to close", () => {
  const client = new QueryClient();
  const key = terminalListKey("env", "chat");
  let refreshes = 0;

  client.setQueryData(key, [TERMINAL]);
  watchAccountLogin(
    client,
    "env",
    "chat",
    "login",
    () => {
      refreshes += 1;
    },
    CONNECTION,
  );
  client.setQueryData(key, [{ ...TERMINAL, ended: { reason: "exited", exit_code: 0 } }]);

  assert.equal(refreshes, 1);
  client.clear();
});

test("unrelated terminal lists and cache removal never claim a successful login", () => {
  const client = new QueryClient();
  const key = terminalListKey("env", "chat");
  let refreshes = 0;

  client.setQueryData(key, [TERMINAL]);
  watchAccountLogin(
    client,
    "env",
    "chat",
    "login",
    () => {
      refreshes += 1;
    },
    CONNECTION,
  );
  client.setQueryData(terminalListKey("other", "chat"), []);
  client.removeQueries({ queryKey: key });

  assert.equal(refreshes, 0);
  client.clear();
});

test("a refetch starting with a cached empty list is not a closed login terminal", async () => {
  const client = new QueryClient();
  const key = terminalListKey("env", "chat");
  let refreshes = 0;

  client.setQueryData(key, []);
  watchAccountLogin(
    client,
    "env",
    "chat",
    "login",
    () => {
      refreshes += 1;
    },
    CONNECTION,
  );

  const loading = client.fetchQuery({ queryKey: key, queryFn: async () => [TERMINAL] });

  assert.equal(refreshes, 0);
  await loading;
  client.setQueryData(key, []);

  assert.equal(refreshes, 1);
  client.clear();
});
