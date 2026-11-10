import assert from "node:assert/strict";
import { test } from "node:test";

import { chatLinkId } from "./markdown-chat-link.ts";

const PAGE = "https://mac.example.ts.net:7420/";
const ID = "0190a1b2-c3d4-4e5f-8a9b-0c1d2e3f4a5b";

test("a relative or same-origin chat link gives its id", () => {
  assert.equal(chatLinkId(`?c=${ID}`, PAGE), ID);
  assert.equal(chatLinkId(`/?c=${ID}`, PAGE), ID);
  assert.equal(chatLinkId(`${PAGE}?c=${ID}`, PAGE), ID);
});

test("another site, scheme or page never counts", () => {
  for (const raw of [
    `https://evil.example/?c=${ID}`,
    `javascript:alert(1)//?c=${ID}`,
    `data:text/html,?c=${ID}`,
    `${PAGE}other?c=${ID}`,
    `${PAGE}?view=settings&c=${ID}`,
  ]) {
    assert.equal(chatLinkId(raw, PAGE), null, raw);
  }
});

test("a malformed id or empty link is refused", () => {
  for (const raw of ["", "?c=", "?c=../x", "?c=ABC", `?c=${ID}x`]) {
    assert.equal(chatLinkId(raw, PAGE), null, raw);
  }
});
