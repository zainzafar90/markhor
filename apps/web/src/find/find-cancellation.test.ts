import assert from "node:assert/strict";
import { test } from "node:test";

import { createHttpApi } from "../api/http-api.ts";
import { createBlockIndex } from "../transcript/store/transcript-blocks.ts";
import { createFindStore } from "./find-store.ts";

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

test("replacing or closing a query aborts its actual HTTP request", async () => {
  const signals: (AbortSignal | null)[] = [];
  const api = createHttpApi({
    baseUrl: "http://fake",
    token: () => null,
    fetch: async (_input, init) => {
      const signal = init?.signal ?? null;

      signals.push(signal);

      return new Promise<Response>((_resolve, reject) => {
        signal?.addEventListener(
          "abort",
          () => reject(new DOMException("cancelled", "AbortError")),
          { once: true },
        );
      });
    },
  });
  const find = createFindStore("chat", createBlockIndex(), {
    api,
    onUnauthorized: () => assert.fail("unexpected 401"),
    retryMs: 0,
    debounceMs: 0,
  });

  find.open();
  find.setQuery("queue");
  await tick();

  const first = signals[0];

  assert.ok(first);
  find.setQuery("turn");
  assert.equal(first.aborted, true);
  await tick();

  const second = signals[1];

  assert.ok(second);
  find.close();
  assert.equal(second.aborted, true);
  await tick();
  assert.equal(signals.length, 2, "cancelled requests cannot retry");
  find.dispose();
});

const stops: readonly ("close" | "dispose")[] = ["close", "dispose"];

for (const stop of stops) {
  test(`${stop} cancels a pending retry instead of issuing another search`, async () => {
    let calls = 0;
    const find = createFindStore("chat", createBlockIndex(), {
      api: {
        findInChat: async () => {
          calls += 1;
          return { kind: "unknown", reason: "restarting" };
        },
      },
      onUnauthorized: () => assert.fail("unexpected 401"),
      retryMs: 10,
      debounceMs: 0,
    });

    find.open();
    find.setQuery("queue");
    await tick();
    find[stop]();
    await new Promise((resolve) => setTimeout(resolve, 25));
    assert.equal(calls, 1);
    find.dispose();
  });
}
