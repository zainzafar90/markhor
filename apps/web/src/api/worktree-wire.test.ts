import assert from "node:assert/strict";
import { test } from "node:test";

import { createHttpCall, json } from "./http-call.ts";
import { openEventStream } from "./event-stream.ts";

test("http capability negotiation stays inside the legacy cors allowlist", async () => {
  let capability: string | null = null;
  const call = createHttpCall({ baseUrl: "", token: () => null }, async (_url, init) => {
    const headers = new Headers(init?.headers);

    assert.equal(headers.has("X-Markhor-Worktrees"), false);
    capability = headers.get("Accept");

    return new Response("{}");
  });

  await call(
    "GET",
    "/v1/worktrees",
    json((value) => value),
  );
  assert.equal(capability, "application/json; markhor-worktrees=1; markhor-summary=1");
});

test("event capability negotiation stays inside the legacy cors allowlist", async () => {
  const { promise, resolve } = Promise.withResolvers<Headers>();
  const stop = openEventStream({
    baseUrl: "",
    token: () => null,
    after: 0,
    fetch: async (_url, init) => {
      const headers = new Headers(init?.headers);

      resolve(headers);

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

  const headers = await promise;

  stop();
  assert.equal(headers.has("X-Markhor-Worktrees"), false);
  assert.equal(
    headers.get("Accept"),
    "text/event-stream; markhor-worktrees=1; markhor-live-output=1; markhor-clone-progress=1; markhor-background-tasks=1",
  );
});
