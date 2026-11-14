import assert from "node:assert/strict";
import { test } from "node:test";

import { machineKind, machineNote, remoteMachine } from "./deck-machine-kind.ts";

test("a Mac or other personal computer reads as personal", () => {
  assert.equal(machineKind("Zains-MacBook-Pro"), "personal");
  assert.equal(machineKind("studio-iMac"), "personal");
  assert.equal(machineKind("work-laptop"), "personal");
});

test("a VPS or Linux host reads as a server", () => {
  assert.equal(machineKind("ubuntu-32gb-fsn1-1"), "server");
  assert.equal(machineKind("VPS"), "server");
});

test("the note names the machine", () => {
  assert.equal(machineNote("ubuntu-32gb-fsn1-1"), "Runs on ubuntu-32gb-fsn1-1");
});

const sessions = [
  { environment: { key: "a", label: "Mac", current: true } },
  { environment: { key: "b", label: "VPS", current: false } },
];

test("only a chat on another machine names it", () => {
  assert.equal(remoteMachine(sessions, "a"), null);
  assert.equal(remoteMachine(sessions, "b"), "VPS");
  assert.equal(remoteMachine(sessions, "zzz"), null);
});
