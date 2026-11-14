import assert from "node:assert/strict";
import { test } from "node:test";

import { playerReducer, type PlayRequest, type Playing } from "./page-player-state.ts";

const REQUEST: PlayRequest = {
  conversationId: "c1",
  path: "out/a.html",
  name: "a.html",
  title: "A",
};

function playing(): Playing {
  const state = playerReducer(null, { kind: "play", request: REQUEST });

  assert.ok(state !== null);

  return state;
}

test("play opens a page with no reloads", () => {
  assert.deepEqual(playing(), { ...REQUEST, shownBy: null, reloads: 0 });
});

test("one page plays at a time: a second play replaces the first", () => {
  const next = playerReducer(playing(), {
    kind: "play",
    request: { ...REQUEST, path: "b.html", name: "b.html", title: "B" },
  });

  assert.equal(next?.path, "b.html");
  assert.equal(next?.reloads, 0);
});

test("the first sighting of the path only records the card", () => {
  const next = playerReducer(playing(), { kind: "shown", path: "out/a.html", blockId: "b1" });

  assert.equal(next?.shownBy, "b1");
  assert.equal(next?.reloads, 0);
});

test("a newer card for the same path reloads once; the same card does not", () => {
  const first = playerReducer(playing(), { kind: "shown", path: "out/a.html", blockId: "b1" });
  const same = playerReducer(first, { kind: "shown", path: "out/a.html", blockId: "b1" });
  const newer = playerReducer(same, { kind: "shown", path: "out/a.html", blockId: "b2" });

  assert.equal(same?.reloads, 0);
  assert.equal(newer?.reloads, 1);
});

test("another path shown does not touch the open page", () => {
  const state = playing();

  assert.equal(playerReducer(state, { kind: "shown", path: "x.html", blockId: "b9" }), state);
});

test("retitling with the same title keeps the same state", () => {
  const state = playing();

  assert.equal(playerReducer(state, { kind: "retitle", title: state.title }), state);
  assert.equal(playerReducer(state, { kind: "retitle", title: "New" })?.title, "New");
});

test("reload bumps the count and close ends the session", () => {
  assert.equal(playerReducer(playing(), { kind: "reload" })?.reloads, 1);
  assert.equal(playerReducer(playing(), { kind: "close" }), null);
  assert.equal(playerReducer(null, { kind: "reload" }), null);
});
