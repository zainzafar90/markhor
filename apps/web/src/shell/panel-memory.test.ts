import assert from "node:assert/strict";
import { test } from "node:test";

import {
  DEFAULT_MEMORY,
  nextPanelState,
  paneAt,
  seenAt,
  type PanelAction,
  type PanelState,
} from "./panel-memory.ts";
import type { PanelWidth } from "./use-shell-width.ts";

const FRESH: PanelState = { memory: DEFAULT_MEMORY, moment: null };
const OPEN: PanelState = { memory: { wide: true, medium: false }, moment: null };

function run(state: PanelState, steps: [PanelWidth, PanelAction][]): PanelState {
  return steps.reduce((next, [width, action]) => nextPanelState(next, width, action), state);
}

test("a fresh browser shows no right pane at any width", () => {
  assert.equal(paneAt(FRESH, "wide"), "closed");
  assert.equal(paneAt(FRESH, "medium"), "closed");
  assert.equal(paneAt(FRESH, "phone"), "closed");
});

test("each width class restores what it last had, so a resize never surprises", () => {
  const state = run(OPEN, [
    ["medium", "toggle"],
    ["wide", "toggle"],
  ]);

  assert.equal(paneAt(state, "medium"), "panel");
  assert.equal(paneAt(state, "wide"), "closed");
});

test("open at wide, close at medium: both survive a reload because both are saved", () => {
  const state = run(OPEN, [
    ["medium", "toggle"],
    ["medium", "close"],
  ]);

  assert.deepEqual(state.memory, { wide: true, medium: false });
});

test("a phone sheet closes on rotate to wide and stays closed on rotate back", () => {
  const opened = run(OPEN, [["phone", "toggle"]]);

  assert.equal(paneAt(opened, "phone"), "panel");
  assert.equal(paneAt(opened, "wide"), "panel");

  const rotated = run(opened, [["wide", "toggle"]]);

  assert.equal(paneAt(rotated, "phone"), "closed");
  assert.deepEqual(rotated.memory, { wide: false, medium: false });
});

test("the phone never writes memory, so desktop state is not changed by a phone tap", () => {
  const state = run(FRESH, [
    ["phone", "toggle"],
    ["phone", "close"],
  ]);

  assert.deepEqual(state.memory, DEFAULT_MEMORY);
});

test("the diff belongs to the width it opened in, so crossing a line drops it", () => {
  const diff = run(OPEN, [["wide", { open: "diff" }]]);

  assert.equal(paneAt(diff, "wide"), "diff");
  assert.equal(paneAt(diff, "medium"), "closed");
});

test("toggle from the diff shows the panel, as the header button promises", () => {
  const state = run(OPEN, [
    ["wide", { open: "diff" }],
    ["wide", "toggle"],
  ]);

  assert.equal(paneAt(state, "wide"), "panel");
});

test("closing the diff goes back to the panel it came from", () => {
  const state = run(OPEN, [
    ["medium", "toggle"],
    ["medium", { open: "diff" }],
    ["medium", { close: "diff" }],
  ]);

  assert.equal(paneAt(state, "medium"), "panel");
});

test("a phone sheet stays closed after a rotate round trip, as the moment ended at wide", () => {
  const opened = run(OPEN, [["phone", "toggle"]]);
  const back = seenAt(seenAt(opened, "wide"), "phone");

  assert.equal(paneAt(back, "phone"), "closed");
});

test("the PR and Files tabs open in place of the panel, like the diff", () => {
  const pr = run(OPEN, [["wide", { open: "pr" }]]);
  const files = run(OPEN, [["wide", { open: "files" }]]);

  assert.equal(paneAt(pr, "wide"), "pr");
  assert.equal(paneAt(files, "wide"), "files");
  assert.equal(paneAt(pr, "medium"), "closed");
});

test("one tab shows at a time, so opening Files replaces the PR", () => {
  const state = run(OPEN, [
    ["wide", { open: "pr" }],
    ["wide", { open: "files" }],
  ]);

  assert.equal(paneAt(state, "wide"), "files");
});

test("closing a tab that is not showing leaves the one that is", () => {
  const state = run(OPEN, [
    ["wide", { open: "pr" }],
    ["wide", { close: "files" }],
    ["wide", { close: "diff" }],
  ]);

  assert.equal(paneAt(state, "wide"), "pr");
});

test("closing the PR or Files tab goes back to the panel it came from", () => {
  const pr = run(OPEN, [
    ["wide", { open: "pr" }],
    ["wide", { close: "pr" }],
  ]);
  const files = run(OPEN, [
    ["wide", { open: "files" }],
    ["wide", { close: "files" }],
  ]);

  assert.equal(paneAt(pr, "wide"), "panel");
  assert.equal(paneAt(files, "wide"), "panel");
});

test("leaving a tab opened from a closed panel lands on the panel", () => {
  const wide = run(FRESH, [
    ["wide", { open: "files" }],
    ["wide", { close: "files" }],
  ]);
  const phone = run(FRESH, [
    ["phone", { open: "diff" }],
    ["phone", { close: "diff" }],
  ]);

  assert.equal(paneAt(wide, "wide"), "panel");
  assert.equal(paneAt(phone, "phone"), "panel");
});

test("toggle from the PR tab shows the panel, as the header button promises", () => {
  const state = run(OPEN, [
    ["wide", { open: "pr" }],
    ["wide", "toggle"],
  ]);

  assert.equal(paneAt(state, "wide"), "panel");
});

test("the terminal opens and closes through the same actions as the other tabs", () => {
  const opened = run(OPEN, [["wide", { open: "terminal" }]]);
  const closed = run(opened, [["wide", { close: "terminal" }]]);

  assert.equal(paneAt(opened, "wide"), "terminal");
  assert.equal(paneAt(closed, "wide"), "panel");
});

test("opening the terminal replaces the Files tab and toggle returns to the panel", () => {
  const state = run(OPEN, [
    ["wide", { open: "files" }],
    ["wide", { open: "terminal" }],
  ]);

  assert.equal(paneAt(state, "wide"), "terminal");
  assert.equal(paneAt(run(state, [["wide", "toggle"]]), "wide"), "panel");
});

test("the preview opens and closes through the same actions and never survives a width change", () => {
  const opened = run(OPEN, [["wide", { open: "preview" }]]);
  const closed = run(opened, [["wide", { close: "preview" }]]);

  assert.equal(paneAt(opened, "wide"), "preview");
  assert.equal(paneAt(closed, "wide"), "panel");
  assert.equal(paneAt(opened, "medium"), "closed");
});

test("closing another tab leaves the open preview alone", () => {
  const state = run(OPEN, [
    ["wide", { open: "preview" }],
    ["wide", { close: "terminal" }],
  ]);

  assert.equal(paneAt(state, "wide"), "preview");
});
