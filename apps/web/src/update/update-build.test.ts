import assert from "node:assert/strict";
import { test } from "node:test";

import { buildAction, hasTypedDraft, parseBuild } from "./update-build.ts";

const idle = { typing: false, running: false };

function fakeStore(entries: Map<string, string>) {
  return {
    length: entries.size,
    key: (at: number) => [...entries.keys()][at] ?? null,
    getItem: (key: string) => entries.get(key) ?? null,
  };
}

test("same build does nothing", () => {
  assert.equal(buildAction({ loaded: "a1", served: "a1", ...idle }), "none");
});

test("a different build reloads when idle", () => {
  assert.equal(buildAction({ loaded: "a1", served: "b2", ...idle }), "reload");
});

test("typing in progress only shows the notice", () => {
  assert.equal(buildAction({ loaded: "a1", served: "b2", typing: true, running: false }), "notice");
});

test("a run in progress only shows the notice", () => {
  assert.equal(buildAction({ loaded: "a1", served: "b2", typing: false, running: true }), "notice");
});

test("an unreadable or dev build never acts", () => {
  assert.equal(buildAction({ loaded: "a1", served: null, ...idle }), "none");
  assert.equal(buildAction({ loaded: "__MARKHOR_BUILD__", served: "b2", ...idle }), "none");
});

test("parses the stamp from the shell", () => {
  assert.equal(parseBuild('<head><meta name="markhor-build" content="abc123" /></head>'), "abc123");
  assert.equal(parseBuild("<html></html>"), null);
});

test("finds a non-empty draft only", () => {
  const items = new Map([
    ["markhor.draft:a", ""],
    ["other", "x"],
  ]);

  assert.equal(hasTypedDraft(fakeStore(items)), false);
  items.set("markhor.draft:b", "hello");
  assert.equal(hasTypedDraft(fakeStore(items)), true);
});
