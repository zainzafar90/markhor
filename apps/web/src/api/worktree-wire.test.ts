import assert from "node:assert/strict";
import { test } from "node:test";

import { createHttpCall, json } from "./http-call.ts";
import { openEventStream } from "./event-stream.ts";

test("http requests advertise worktree wire support", async () => {
  let capability: string | null = null;
  const call = createHttpCall({ baseUrl: "", token: () => null }, async (_url, init) => {
    capability = new Headers(init?.headers).get("X-Zenro-Worktrees");

    return new Response("{}");
  });

  await call(
    "GET",
    "/v1/worktrees",
    json((value) => value),
  );
  assert.equal(capability, "1");
});

test("event streams advertise worktree wire support", async () => {
  const { promise, resolve } = Promise.withResolvers<string | null>();
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    after: 0,
    fetch: async (_url, init) => {
      resolve(new Headers(init?.headers).get("X-Zenro-Worktrees"));

      return new Response("", { status: 401 });
    },
    handlers: {
      batch: (apply) => apply(),
      onEvent: () => {},
      onResync: () => {},
      onConnection: () => {},
      onUnauthorized: () => {},
    },
  });

  assert.equal(await promise, "1");
  stop();
});
