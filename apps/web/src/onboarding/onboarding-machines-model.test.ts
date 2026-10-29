import assert from "node:assert/strict";
import { test } from "node:test";

import {
  machineNote,
  machineRing,
  peerIndex,
  type MachineInfo,
} from "./onboarding-machines-model.ts";

function info(patch: Partial<MachineInfo>): MachineInfo {
  return { key: "a", label: "A", current: false, status: "online", ...patch };
}

test("an online machine is a green ring, a connecting one is the working ring", () => {
  assert.equal(machineRing(info({ status: "online" })), "done");
  assert.equal(machineRing(info({ status: "connecting" })), "working");
});

test("an offline peer is asleep, shown with the dotted ring, never as a failure", () => {
  assert.equal(machineRing(info({ status: "offline" })), "shelved");
});

test("this machine going offline, or needing pairing again, is a failure", () => {
  assert.equal(machineRing(info({ status: "offline", current: true })), "failed");
  assert.equal(machineRing(info({ status: "unauthorized" })), "failed");
});

test("the note says only what the status tells, with no invented facts", () => {
  assert.equal(machineNote(info({ current: true })), "Folders here run here.");
  assert.equal(machineNote(info({ status: "connecting" })), "Its lights blink until it answers.");
  assert.equal(machineNote(info({ status: "offline" })), "Wake it and we'll look again.");
  assert.match(machineNote(info({ status: "unauthorized" })), /can't reach/i);
});

test("peers count only the machines before them that are not this one", () => {
  const infos = [info({ current: true, key: "a" }), info({ key: "b" }), info({ key: "c" })];

  assert.equal(peerIndex(infos, 0), 0);
  assert.equal(peerIndex(infos, 1), 0);
  assert.equal(peerIndex(infos, 2), 1);
});
