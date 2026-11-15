import assert from "node:assert/strict";
import { test } from "node:test";

import type { PageLink } from "./page-api.ts";
import { pageLinkAt, readyState } from "./page-link-state.ts";

const LINK: PageLink = {
  linkId: "l1",
  playUrl: "/page/l1",
  stillUrl: "/page/l1?still=1",
  title: "T",
  size: 1,
  expiresInSecs: 600,
};

test("no request means idle, an unanswered request means loading", () => {
  assert.deepEqual(pageLinkAt(null, null), { kind: "idle" });
  assert.deepEqual(pageLinkAt("a", null), { kind: "loading" });
});

test("an answer for another request is ignored", () => {
  const settled = { key: "a", value: readyState(LINK, 0) };

  assert.deepEqual(pageLinkAt("b", settled), { kind: "loading" });
  assert.equal(pageLinkAt("a", settled), settled.value);
});

test("a ready link ends when its seconds run out", () => {
  assert.deepEqual(readyState(LINK, 1_000), { kind: "ready", link: LINK, deadline: 601_000 });
});
