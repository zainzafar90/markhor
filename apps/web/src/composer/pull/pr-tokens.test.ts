import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrListRow } from "../../contract/git/pull-request-list-contract.ts";
import { prInsert } from "./pr-items.ts";
import { prTokens, withoutPr } from "./pr-tokens.ts";

const row = {
  number: 42,
  title: "Fix [login] flow",
  url: "https://github.com/acme/app/pull/42",
} as PrListRow;

test("the inserted link reads back as one token", () => {
  const text = `see ${prInsert(row)}now`;
  const tokens = prTokens(text);

  assert.equal(tokens.length, 1);
  assert.equal(tokens[0]?.number, 42);
  assert.equal(tokens[0]?.url, row.url);
});

test("removing a token leaves the other text", () => {
  const text = `see ${prInsert(row)}now`;

  const [token] = prTokens(text);

  assert.ok(token);
  assert.equal(withoutPr(text, token), "see now");
});

test("plain links and non-pull urls are not tokens", () => {
  assert.equal(prTokens("[#1 x](https://github.com/a/b/issues/1)").length, 0);
  assert.equal(prTokens("[docs](https://github.com/a/b/pull/1)").length, 0);
  assert.equal(prTokens("[#1 x](http://evil/pull/1)").length, 0);
});

test("tokens are capped", () => {
  const many = prInsert(row).repeat(30);

  assert.equal(prTokens(many).length, 20);
});
