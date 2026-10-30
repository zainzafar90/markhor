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

  storage.setItem("markhor.environments.v2", '{"url":1}');
  assert.equal(loadPairings(() => storage).kind, "unreadable");

  const older = memoryStorage();

  older.setItem("markhor.environments.v1", '{"url":1}');
  assert.equal(loadPairings(() => older).kind, "unreadable");

  assert.deepEqual(loadPairings(blocked), { kind: "unreadable", reason: "SecurityError" });
  assert.equal(savePairings(blocked, paired), false);
});

test("namespaced storage only sees its own keys", () => {
  const shared = memoryStorage();
  const mac = namespacedStorage(shared, "mac");

  shared.setItem("markhor.send.v1:e:c", "here");
  mac.setItem("markhor.send.v1:e:d", "there");

  assert.equal(mac.length, 1);
  assert.equal(mac.key(0), "markhor.send.v1:e:d");
  assert.equal(mac.getItem("markhor.send.v1:e:c"), null);
  mac.removeItem("markhor.send.v1:e:d");
  assert.equal(shared.length, 1);
});

test("a lost connection reads as offline, a refused token as unpaired", () => {
  assert.equal(environmentStatus("connected", false), "online");
  assert.equal(environmentStatus("reconnecting", false), "offline");
  assert.equal(environmentStatus("offline", false), "offline");
  assert.equal(environmentStatus("connecting", false), "connecting");
  assert.equal(environmentStatus("connected", true), "unauthorized");
});

const V1 = "markhor.environments.v1";
const V2 = "markhor.environments.v2";

/* the reader on main: url and token only */
function oldClientReads(storage: ReturnType<typeof memoryStorage>): unknown[] {
  const list: unknown = JSON.parse(storage.getItem(V1) ?? "[]");

  assert.ok(Array.isArray(list));
  list.forEach((item) => {
    assert.ok(typeof item === "object" && item !== null);
    assert.deepEqual(Object.keys(item).toSorted(), ["token", "url"]);
  });

  return list;
}

test("a list saved by the older build still loads", () => {
  const storage = memoryStorage();

  storage.setItem(V1, JSON.stringify([{ url: "https://mac:1", token: "a" }]));

  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [{ url: "https://mac:1", token: "a" }] },
  );
});

test("names and switches are saved in v2, and the older build still reads the v1 list", () => {
  const storage = memoryStorage();
  const pairings = [
    { url: "https://mac:1", token: "a", name: "Mac", off: true },
    { url: "https://vps:1", token: "b", name: "VPS" },
  ];

  assert.equal(
    savePairings(() => storage, pairings),
    true,
  );
  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings },
  );
  assert.deepEqual(oldClientReads(storage), [{ url: "https://vps:1", token: "b" }]);
});

test("v2 wins over a stale v1, and removing a server removes its token from both", () => {
  const storage = memoryStorage();
  const keep = { url: "https://vps:1", token: "b" };

  storage.setItem(V1, JSON.stringify([{ url: "https://mac:1", token: "a" }, keep]));
  savePairings(() => storage, [keep]);

  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [keep] },
  );
  assert.equal(JSON.stringify([...storage.items.values()]).includes('"a"'), false);
});

test("an unreadable v2 never falls back to a v1 that may hold removed tokens", () => {
  const storage = memoryStorage();

  storage.setItem(V1, JSON.stringify([{ url: "https://mac:1", token: "a" }]));
  storage.setItem(V2, '[{"url":"https://mac:1","token":"a","later":1}]');

  assert.equal(loadPairings(() => storage).kind, "unreadable");
  assert.equal(storage.getItem(V1)?.includes('"a"'), true);
});

test("a save is a failure when either list could not be written", () => {
  const storage = memoryStorage();
  const setItem = storage.setItem.bind(storage);

  storage.setItem = (key, value) => {
    if (key === V1) {
      throw new Error("quota");
    }

    setItem(key, value);
  };

  const warn = console.warn;

  console.warn = () => {};

  try {
    assert.equal(
      savePairings(() => storage, [{ url: "https://mac:1", token: "a" }]),
      false,
    );
  } finally {
    console.warn = warn;
  }
});
