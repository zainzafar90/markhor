import assert from "node:assert/strict";
import { test } from "node:test";

import { createLazyApi } from "./lazy-api.ts";

type Pair = { double(value: number): Promise<number> };

test("a lazy client loads once and forwards the call", async () => {
  let loads = 0;
  const api = createLazyApi<Pair>({ double: true }, async () => {
    loads += 1;

    return { double: async (value) => value * 2 };
  });

  assert.equal(await api.double(2), 4);
  assert.equal(await api.double(3), 6);
  assert.equal(loads, 1);
});

test("a client that fails to load answers unknown, then retries", async () => {
  const quiet = console.error;
  let attempts = 0;
  const api = createLazyApi<Pair>({ double: true }, async () => {
    attempts += 1;

    if (attempts === 1) {
      throw new Error("offline");
    }

    return { double: async (value) => value * 2 };
  });

  console.error = () => undefined;

  try {
    assert.deepEqual(await api.double(1), {
      kind: "unknown",
      reason: "network error: the client code did not load",
    });
  } finally {
    console.error = quiet;
  }

  assert.equal(await api.double(5), 10);
});
