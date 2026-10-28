import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { TerminalStreamHandlers } from "../terminal/terminal-stream.ts";
import { terminalListKey } from "../terminal/terminal-queries.ts";
import { watchAccountLogin } from "./accounts-login-refresh.ts";

function setup() {
  const client = new QueryClient();
  const streams = new Map<string, TerminalStreamHandlers>();
  let refreshes = 0;
  let stops = 0;
  let unauthorized = 0;

  client.getQueryCache().build(client, { queryKey: terminalListKey("env", "chat") });

  const stop = watchAccountLogin(
    client,
    "env",
    "chat",
    "login",
    () => {
      refreshes += 1;
    },
    {
      streamTerminal(id: string, handlers: TerminalStreamHandlers) {
        streams.set(id, handlers);

        return () => {
          stops += 1;
        };
      },
      reportUnauthorized: () => {
        unauthorized += 1;
      },
    },
  );

  return { client, streams, stop, counts: () => ({ refreshes, stops, unauthorized }) };
}

test("a background login exit refreshes accounts without a terminal-list update", () => {
  const { client, streams, counts } = setup();
  const handlers = streams.get("login");

  handlers?.onEnded({ reason: "exited", exit_code: 0 });
  handlers?.onEnded({ reason: "exited", exit_code: 0 });
  client.setQueryData(terminalListKey("env", "chat"), []);

  assert.deepEqual([...streams.keys()], ["login"]);
  assert.deepEqual(counts(), { refreshes: 1, stops: 1, unauthorized: 0 });
  client.clear();
});

test("a closed background login terminal refreshes from its own stream", () => {
  const { client, streams, counts } = setup();

  streams.get("login")?.onGone();

  assert.equal(counts().refreshes, 1);
  assert.equal(counts().stops, 1);
  client.clear();
});

test("removing the login query disconnects its background watcher without refreshing", () => {
  const { client, streams, counts } = setup();
  const key = terminalListKey("env", "chat");

  client.removeQueries({ queryKey: key });
  streams.get("login")?.onEnded({ reason: "exited", exit_code: 0 });

  assert.deepEqual(counts(), { refreshes: 0, stops: 1, unauthorized: 0 });
  client.clear();
});

for (const event of ["onOff", "onUnauthorized"] as const) {
  test(`${event} disconnects the login watcher without claiming completion`, () => {
    const { client, streams, counts } = setup();

    streams.get("login")?.[event]();
    streams.get("login")?.onGone();

    assert.deepEqual(counts(), {
      refreshes: 0,
      stops: 1,
      unauthorized: event === "onUnauthorized" ? 1 : 0,
    });
    client.clear();
  });
}
