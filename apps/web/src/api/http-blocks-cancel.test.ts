import assert from "node:assert/strict";
import { test } from "node:test";

import { createHttpApi } from "./http-api.ts";

test("history requests forward caller cancellation through the HTTP transport", async () => {
  const controller = new AbortController();
  const received: { signal: AbortSignal | null } = { signal: null };
  const api = createHttpApi({
    baseUrl: "http://localhost",
    token: () => null,
    fetch: async (url, options) => {
      assert.match(String(url), /conversations\/chat\/blocks\?limit=\d+&before=42$/);
      received.signal = options?.signal ?? null;

      return new Promise((_resolve, reject) => {
        received.signal?.addEventListener(
          "abort",
          () => reject(new DOMException("Aborted", "AbortError")),
          { once: true },
        );
      });
    },
  });
  const request = api.getBlocks("chat", 42, controller.signal);

  assert.equal(received.signal?.aborted, false);
  controller.abort();
  assert.equal(received.signal?.aborted, true);
  assert.equal((await request).kind, "unknown");
});
