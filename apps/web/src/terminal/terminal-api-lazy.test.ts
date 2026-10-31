import assert from "node:assert/strict";
import { test } from "node:test";

import type { HttpCall } from "../api/http-call.ts";
import { createLazyTerminalApi } from "./terminal-api-lazy.ts";

const ID = "01920000-0000-7000-8000-00000000d101";

function setup() {
  const calls: string[] = [];
  const fetched: string[] = [];
  const call: HttpCall = (method, path) => {
    calls.push(`${method} ${path}`);

    return Promise.resolve({ kind: "unknown", reason: "stub" });
  };
  const api = createLazyTerminalApi(call, {
    baseUrl: "http://x",
    token: () => null,
    fetch: (input) => {
      fetched.push(String(input));

      return Promise.resolve(new Response("{}", { status: 404 }));
    },
  });

  return { api, calls, fetched };
}

test("the first call loads the real client and reaches the server path", async () => {
  const { api, calls } = setup();

  await api.getTerminalAccess();
  await api.closeTerminal(ID);

  assert.deepEqual(calls, ["GET /v1/terminals/access", `POST /v1/terminals/${ID}/close`]);
});

test("a stream stopped before the client loads never connects", async () => {
  const { api, fetched } = setup();
  const stop = api.streamTerminal(ID, {
    onWrite: () => undefined,
    onReset: () => undefined,
    onEnded: () => undefined,
    onState: () => undefined,
    onGone: () => undefined,
    onOff: () => undefined,
    onUnauthorized: () => undefined,
    onFailed: () => undefined,
  });

  stop();
  await new Promise((resolve) => setTimeout(resolve, 20));

  assert.deepEqual(fetched, []);
});

test("a started stream reaches the output path of its terminal", async () => {
  const { api, fetched } = setup();
  const gone = new Promise<void>((resolve) => {
    api.streamTerminal(ID, {
      onWrite: () => undefined,
      onReset: () => undefined,
      onEnded: () => undefined,
      onState: () => undefined,
      onGone: resolve,
      onOff: () => undefined,
      onUnauthorized: () => undefined,
      onFailed: () => undefined,
    });
  });

  await gone;

  assert.deepEqual(fetched, [`http://x/v1/terminals/${ID}/output?after=0`]);
});
