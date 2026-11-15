import assert from "node:assert/strict";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readPageLink, readPageRenew } from "./page-link-contract.ts";

const LINK = {
  link_id: "0123456789abcdef0123456789abcdef",
  url: "/page/0123456789abcdef0123456789abcdef",
  title: "Orbit toy",
  size: 2048,
  expires_in_secs: 600,
};

test("a page link reply reads its five fields", () => {
  assert.deepEqual(readPageLink(LINK), LINK);
});

test("a url that is not the page route for its id is refused", () => {
  for (const url of [
    "https://evil.example/page/0123456789abcdef0123456789abcdef",
    "/page/other0123456789abcdef",
    "/page/0123456789abcdef0123456789abcdef?x=1",
    "//evil.example/page/0123456789abcdef0123456789abcdef",
  ]) {
    assert.equal(parseWith(readPageLink, { ...LINK, url }).ok, false, url);
  }
});

test("a missing or negative field is refused", () => {
  assert.equal(parseWith(readPageLink, { ...LINK, title: undefined }).ok, false);
  assert.equal(parseWith(readPageLink, { ...LINK, expires_in_secs: -1 }).ok, false);
});

test("a renew reply reads the seconds left", () => {
  assert.deepEqual(readPageRenew({ expires_in_secs: 600 }), { expires_in_secs: 600 });
});
