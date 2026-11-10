import assert from "node:assert/strict";
import { afterEach, test } from "node:test";

import { keepBusy, updateAction, updateNote, updatesPart } from "./desktop-updates.ts";

afterEach(() => {
  Reflect.deleteProperty(globalThis, "window");
});

test("the part exists only when the app injects all four calls", () => {
  Reflect.set(globalThis, "window", { __markhorShell: { updater: { check() {} } } });
  assert.equal(updatesPart(), null);
});

test("only an offered update can be installed, only a ready one restarts", () => {
  assert.equal(updateAction({ kind: "available", version: "2", notes: null }), "install");
  assert.equal(updateAction({ kind: "ready", version: "2" }), "restart");
  assert.equal(updateAction({ kind: "up_to_date" }), "check");
  assert.equal(updateAction({ kind: "failed", reason: "x" }), "check");
  assert.equal(updateAction({ kind: "not_set_up" }), null);
  assert.equal(updateAction({ kind: "checking" }), null);
  assert.equal(updateAction({ kind: "downloading", version: "2" }), null);
});

test("notes name the version and the plain reason", () => {
  assert.match(updateNote({ kind: "available", version: "2", notes: "Fixes." }), /2 is available/);
  assert.equal(updateNote({ kind: "failed", reason: "Offline." }), "Offline.");
  assert.match(updateNote({ kind: "not_set_up" }), /not set up/);
});

test("a refresh replaces idle states but not a check or download in flight", () => {
  const next = { kind: "up_to_date" } as const;

  assert.equal(keepBusy(null, next, false), next);
  assert.equal(keepBusy({ kind: "failed", reason: "x" }, next, true), next);
  assert.deepEqual(keepBusy({ kind: "checking" }, next, true), { kind: "checking" });
  assert.deepEqual(keepBusy({ kind: "downloading", version: "2" }, next, true), {
    kind: "downloading",
    version: "2",
  });
});

test("a busy state this window does not own takes the native refresh", () => {
  const next = { kind: "up_to_date" } as const;

  assert.equal(keepBusy({ kind: "checking" }, next, false), next);
  assert.equal(keepBusy({ kind: "downloading", version: "2" }, next, false), next);
});
