import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-record.ts";
import { loadPairings, savePairings, withPairing } from "./environment-pairing.ts";
import {
  activePairings,
  cleanServerName,
  pairingName,
  withName,
  withSwitchedOff,
} from "./pairing-edit.ts";

const MAC = { url: "https://mac.tail.ts.net:7420", token: "a" };
const VPS = { url: "http://100.88.140.26:7420", token: "b" };

test("a saved name and off switch come back after a reload", () => {
  const storage = memoryStorage();
  const saved = [{ ...MAC, name: "Studio Mac", off: true }, VPS];

  savePairings(() => storage, saved);

  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: saved },
  );
});

test("pairings saved before names existed still load", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.environments.v1", JSON.stringify([MAC]));

  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [MAC] },
  );
});

test("a name that is not text makes the saved list unreadable, not silently dropped", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.environments.v1", JSON.stringify([{ ...MAC, name: 7 }]));

  assert.equal(loadPairings(() => storage).kind, "unreadable");
});

test("a blank name clears the label, so the address names the server again", () => {
  assert.deepEqual(cleanServerName("   "), { kind: "ok", name: null });
  assert.deepEqual(cleanServerName("  Studio Mac "), { kind: "ok", name: "Studio Mac" });
  assert.equal(pairingName(withName([{ ...MAC, name: "Old" }], MAC.url, null)[0] ?? MAC), "mac");
});

test("a name past 60 characters is refused instead of cut short", () => {
  assert.equal(cleanServerName("x".repeat(61)).kind, "invalid");
  assert.equal(cleanServerName("x".repeat(60)).kind, "ok");
});

test("renaming one server leaves the others and the token alone", () => {
  const renamed = withName([MAC, VPS], MAC.url, "Studio Mac");

  assert.deepEqual(renamed, [{ ...MAC, name: "Studio Mac" }, VPS]);
  assert.equal(pairingName(renamed[0] ?? MAC), "Studio Mac");
});

test("switching off keeps the pairing and token, and switching on drops the flag", () => {
  const off = withSwitchedOff([MAC, VPS], MAC.url, true);

  assert.deepEqual(off, [{ ...MAC, off: true }, VPS]);
  assert.deepEqual(withSwitchedOff(off, MAC.url, false), [MAC, VPS]);
});

test("pairing again keeps the label, takes the new token and turns the server back on", () => {
  const again = withPairing([{ ...MAC, name: "Studio Mac", off: true }, VPS], {
    url: MAC.url,
    token: "fresh",
  });

  assert.deepEqual(again, [VPS, { url: MAC.url, token: "fresh", name: "Studio Mac" }]);
});

test("switched-off servers are not given a session, so they sync nothing", () => {
  const off = withSwitchedOff([MAC, VPS], MAC.url, true);

  assert.deepEqual(activePairings(off), [VPS]);
});
