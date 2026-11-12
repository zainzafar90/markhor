import assert from "node:assert/strict";
import { test } from "node:test";

import { fetchRule, type FetchFacts } from "./offline-fetch-rule.ts";

const ORIGIN = "https://mac.example.test";

function facts(patch: Partial<FetchFacts>): FetchFacts {
  return {
    method: "GET",
    url: `${ORIGIN}/`,
    mode: "cors",
    accept: "*/*",
    authorized: false,
    origin: ORIGIN,
    ...patch,
  };
}

test("hashed assets are cache-first, pages are the shell, the rest passes", () => {
  assert.equal(fetchRule(facts({ url: `${ORIGIN}/assets/index-Ab12.js` })), "cache_first");
  assert.equal(fetchRule(facts({ url: `${ORIGIN}/c/123?token=x`, mode: "navigate" })), "shell");
  assert.equal(fetchRule(facts({ url: `${ORIGIN}/favicon.svg` })), "pass");
});

test("API, streams, auth, uploads, other origins and the worker pass through", () => {
  const passes: Partial<FetchFacts>[] = [
    { url: `${ORIGIN}/v1/events?after=3`, accept: "text/event-stream" },
    { url: `${ORIGIN}/v1/conversations`, mode: "navigate" },
    { url: `${ORIGIN}/v1` },
    { url: `${ORIGIN}/assets/a.js`, authorized: true },
    { url: `${ORIGIN}/v1/attachments`, method: "POST" },
    { url: `${ORIGIN}/assets/a.js`, method: "PUT" },
    { url: "https://other.example.test/assets/a.js" },
    { url: `${ORIGIN}/push-worker.js` },
  ];

  for (const patch of passes) {
    assert.equal(fetchRule(facts(patch)), "pass", JSON.stringify(patch));
  }
});
