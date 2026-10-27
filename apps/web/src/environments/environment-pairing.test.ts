import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../send/send-record.ts";
import {
  hostLabel,
  loadPairings,
  parsePairingLink,
  savePairings,
  withPairing,
  withoutPairing,
} from "./environment-pairing.ts";
import { environmentStatus } from "./environment-status.ts";
import { namespacedStorage } from "./namespaced-storage.ts";

const HERE = "https://vps.tail.ts.net";

function blocked(): Storage {
  throw new Error("SecurityError");
}

test("a pairing link gives the origin and token", () => {
  assert.deepEqual(parsePairingLink(" https://mac.tail.ts.net:7420/#token=abc ", HERE), {
    kind: "ok",
    pairing: { url: "https://mac.tail.ts.net:7420", token: "abc" },
  });
  assert.deepEqual(parsePairingLink("http://mac:7420/#pair=c0de", HERE), {
    kind: "claim",
    url: "http://mac:7420",
    code: "c0de",
  });
  assert.equal(parsePairingLink("mac.tail.ts.net", HERE).kind, "invalid");
  assert.equal(parsePairingLink("https://mac.tail.ts.net/", HERE).kind, "invalid");
  assert.equal(parsePairingLink(`${HERE}/#token=x`, HERE).kind, "invalid");
  assert.equal(parsePairingLink("ftp://mac/#token=x", HERE).kind, "invalid");
  assert.equal(hostLabel("https://mac.tail.ts.net:7420"), "mac");
});

test("a machine reached by IP keeps its whole address, since the first part names nothing", () => {
  assert.equal(hostLabel("http://100.88.140.26:7420"), "100.88.140.26");
  assert.equal(hostLabel("http://[fd7a:115c::1]:7420"), "[fd7a:115c::1]");
  assert.equal(hostLabel("https://mac.tail.ts.net:7420"), "mac");
});

test("pairings survive storage; junk and blocked storage read as unreadable", () => {
  const storage = memoryStorage();
  const one = { url: "https://mac:1", token: "a" };
  const paired = withPairing(withPairing([], one), { ...one, token: "b" });

  assert.deepEqual(paired, [{ url: "https://mac:1", token: "b" }]);
  assert.equal(
    savePairings(() => storage, paired),
    true,
  );
  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: paired },
  );
  assert.deepEqual(withoutPairing(paired, "https://mac:1"), []);

  storage.setItem("zenro.environments.v1", '{"url":1}');
  assert.equal(loadPairings(() => storage).kind, "unreadable");

  assert.deepEqual(loadPairings(blocked), { kind: "unreadable", reason: "SecurityError" });
  assert.equal(savePairings(blocked, paired), false);
});

test("namespaced storage only sees its own keys", () => {
  const shared = memoryStorage();
  const mac = namespacedStorage(shared, "mac");

  shared.setItem("zenro.send.v1:e:c", "here");
  mac.setItem("zenro.send.v1:e:d", "there");

  assert.equal(mac.length, 1);
  assert.equal(mac.key(0), "zenro.send.v1:e:d");
  assert.equal(mac.getItem("zenro.send.v1:e:c"), null);
  mac.removeItem("zenro.send.v1:e:d");
  assert.equal(shared.length, 1);
});

test("a lost connection reads as offline, a refused token as unpaired", () => {
  assert.equal(environmentStatus("connected", false), "online");
  assert.equal(environmentStatus("reconnecting", false), "offline");
  assert.equal(environmentStatus("offline", false), "offline");
  assert.equal(environmentStatus("connecting", false), "connecting");
  assert.equal(environmentStatus("connected", true), "unauthorized");
});
