import assert from "node:assert/strict";
import { test } from "node:test";

import type { EnvironmentRef } from "../app/app-session.ts";
import { machineLabeled, parseMachineNames } from "./machine-label.ts";

function session(overrides: Partial<EnvironmentRef> = {}): { environment: EnvironmentRef } {
  const environment = { key: "http://100.88.140.26:7420", label: "100.88.140.26", current: true };

  return { environment: { ...environment, ...overrides } };
}

test("the server's machine name replaces the address label", () => {
  const labeled = machineLabeled(session(), "Zains-MacBook-Pro", []);

  assert.equal(labeled.environment.label, "Zains-MacBook-Pro");
});

test("the address label stays when no name arrived", () => {
  const before = session();

  assert.equal(machineLabeled(before, null, []), before);
  assert.equal(machineLabeled(before, "  ", []), before);
});

test("a name the user chose for the pairing wins", () => {
  const before = session({ current: false });
  const pairings = [{ url: before.environment.key, token: "t", name: "Work Mac" }];

  assert.equal(machineLabeled(before, "Zains-MacBook-Pro", pairings), before);
});

test("a pairing without a name takes the machine name", () => {
  const before = session({ current: false });
  const pairings = [{ url: before.environment.key, token: "t" }];

  assert.equal(machineLabeled(before, "Studio", pairings).environment.label, "Studio");
});

test("hub peers keep the name the hub gave them", () => {
  const before = session({ current: false, machine: { kind: "peer", peer_id: "vps" } });

  assert.equal(machineLabeled(before, "Studio", []), before);
});

test("control characters are stripped and the length is capped", () => {
  const label = machineLabeled(session(), `\u0007${"a".repeat(100)}`, []).environment.label;

  assert.equal(label, "a".repeat(60));
});

test("names parse back out of the joined snapshot", () => {
  assert.deepEqual(parseMachineNames(JSON.stringify(["Mac", null, 3])), ["Mac", null, null]);
  assert.deepEqual(parseMachineNames("{}"), []);
});
