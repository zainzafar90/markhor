import assert from "node:assert/strict";
import { test } from "node:test";

import { IDLE, liveReducer, tileMode } from "./canvas-live-state.ts";

test("playing a tile makes it the only live one", () => {
  const first = liveReducer(IDLE, { kind: "play", path: "a.html" });
  const second = liveReducer(first, { kind: "play", path: "b.html" });

  assert.equal(first.path, "a.html");
  assert.equal(second.path, "b.html");
});

test("stopping returns to idle and remembers where focus goes back", () => {
  const live = liveReducer(IDLE, { kind: "play", path: "a.html" });
  const stopped = liveReducer(live, { kind: "stop" });

  assert.deepEqual(stopped, { path: null, back: "a.html" });
  assert.deepEqual(liveReducer(stopped, { kind: "focused" }), IDLE);
  assert.equal(liveReducer(IDLE, { kind: "stop" }), IDLE);
});

test("playing another tile clears a pending focus return", () => {
  const stopped = liveReducer(liveReducer(IDLE, { kind: "play", path: "a" }), { kind: "stop" });

  assert.equal(liveReducer(stopped, { kind: "play", path: "b" }).back, null);
});

test("a live tile that vanishes from the board stops quietly", () => {
  const live = liveReducer(IDLE, { kind: "play", path: "a.html" });

  assert.deepEqual(liveReducer(live, { kind: "prune", paths: new Set(["b.html"]) }), IDLE);
  assert.equal(liveReducer(live, { kind: "prune", paths: new Set(["a.html"]) }), live);
});

test("a tile is live, a still inside the render set, or a placeholder", () => {
  const live = liveReducer(IDLE, { kind: "play", path: "a" });
  const rendered = new Set(["b"]);

  assert.equal(tileMode(live, "a", rendered), "live");
  assert.equal(tileMode(live, "b", rendered), "still");
  assert.equal(tileMode(live, "c", rendered), "placeholder");
});
