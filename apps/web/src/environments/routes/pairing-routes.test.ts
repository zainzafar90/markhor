import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../../send/send-record.ts";
import { loadPairings, savePairings } from "../environment-pairing.ts";
import {
  activeRoute,
  addRoute,
  addRouteTo,
  attemptOrder,
  moveRoute,
  parseRoute,
  removeRoute,
  routesOf,
  withLast,
} from "./pairing-routes.ts";

const MAC = { url: "http://192.168.1.5:7420", token: "a" };
const TAIL = "http://mac.tail.ts.net:7420";
const HERE = "http://localhost:7420";

function added(pairing: typeof MAC, ...routes: string[]) {
  return routes.reduce<typeof MAC>((now, route) => {
    const result = addRoute(now, route, HERE);

    assert.equal(result.kind, "ok");
    return result.kind === "ok" ? result.pairing : now;
  }, pairing);
}

test("an address with a login, a path or another scheme is refused", () => {
  assert.equal(parseRoute("http://user:pw@host:7420").kind, "invalid");
  assert.equal(parseRoute("http://host:7420/v1").kind, "invalid");
  assert.equal(parseRoute("http://host:7420/#token=x").kind, "invalid");
  assert.equal(parseRoute("ftp://host").kind, "invalid");
  assert.equal(parseRoute("not a url").kind, "invalid");
  assert.deepEqual(parseRoute(" HTTP://Host:7420/ "), { kind: "ok", origin: "http://host:7420" });
});

test("a duplicate, this page, or a fifth extra is refused", () => {
  assert.equal(addRoute(MAC, MAC.url, HERE).kind, "invalid");
  assert.equal(addRoute(MAC, HERE, HERE).kind, "invalid");
  assert.equal(addRoute(added(MAC, TAIL), TAIL, HERE).kind, "invalid");

  const full = added(MAC, "http://a:1", "http://b:1", "http://c:1", "http://d:1");

  assert.equal(addRoute(full, "http://e:1", HERE).kind, "invalid");
});

test("the saved address stays first and extras keep their order", () => {
  const pairing = added(MAC, TAIL, "http://b:1");

  assert.deepEqual(routesOf(pairing), [MAC.url, TAIL, "http://b:1"]);
  assert.deepEqual(routesOf(moveRoute(pairing, "http://b:1", -1)), [MAC.url, "http://b:1", TAIL]);
  assert.equal(moveRoute(pairing, TAIL, -1), pairing);
  assert.deepEqual(routesOf(removeRoute(pairing, TAIL)), [MAC.url, "http://b:1"]);
});

test("a stored extra that fails the check is never used", () => {
  const stored = { ...MAC, routes: ["http://u:p@evil:1", TAIL, TAIL, MAC.url] };

  assert.deepEqual(routesOf(stored), [MAC.url, TAIL]);
});

test("the last working address is remembered, and dropped when removed", () => {
  const pairing = withLast(added(MAC, TAIL), TAIL);

  assert.equal(activeRoute(pairing), TAIL);
  assert.equal(activeRoute(removeRoute(pairing, TAIL)), MAC.url);
  assert.equal("last" in withLast(pairing, MAC.url), false);
  assert.equal(activeRoute({ ...MAC, last: "http://gone:1" }), MAC.url);
});

test("attempts start at the last good address and each is tried once", () => {
  const routes = [MAC.url, TAIL, "http://b:1"];

  assert.deepEqual(attemptOrder(routes, undefined, null), routes);
  assert.deepEqual(attemptOrder(routes, TAIL, null), [TAIL, MAC.url, "http://b:1"]);
  assert.deepEqual(attemptOrder(routes, "http://gone:1", null), routes);
});

test("an address that timed out goes to the back, unless it is the only one", () => {
  const routes = [MAC.url, TAIL];

  assert.deepEqual(attemptOrder(routes, undefined, MAC.url), [TAIL, MAC.url]);
  assert.deepEqual(attemptOrder([MAC.url], undefined, MAC.url), [MAC.url]);
});

test("saved servers without routes load unchanged, and routes survive a reload", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.environments.v2", JSON.stringify([MAC]));
  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: [MAC] },
  );

  const saved = [withLast(added(MAC, TAIL), TAIL)];

  savePairings(() => storage, saved);
  assert.deepEqual(
    loadPairings(() => storage),
    { kind: "ok", pairings: saved },
  );
});

test("routes that are not a list of text make the saved list unreadable", () => {
  const storage = memoryStorage();

  storage.setItem("markhor.environments.v2", JSON.stringify([{ ...MAC, routes: [7] }]));
  assert.equal(loadPairings(() => storage).kind, "unreadable");
  storage.setItem("markhor.environments.v2", JSON.stringify([{ ...MAC, routes: "x" }]));
  assert.equal(loadPairings(() => storage).kind, "unreadable");
});

test("an address is added to the current record, keeping newer edits", () => {
  const fresh = [{ ...MAC, name: "Renamed", off: true }];
  const result = addRouteTo(fresh, MAC.url, TAIL, HERE);

  assert.equal(result.kind, "ok");
  assert.deepEqual(result.kind === "ok" ? result.pairings : [], [
    { ...MAC, name: "Renamed", off: true, routes: [TAIL] },
  ]);
  assert.equal(addRouteTo([], MAC.url, TAIL, HERE).kind, "invalid");
});
