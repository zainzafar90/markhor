import assert from "node:assert/strict";
import { test } from "node:test";

import type { EnvironmentRef } from "../app/app-session.ts";
import { HUB_NEEDED, envOfMachine, machineLabel, moveChoices } from "./transfer-machines.ts";

const HUB: EnvironmentRef = {
  key: "https://vps",
  label: "vps",
  current: true,
  machine: { kind: "local" },
};

const MAC: EnvironmentRef = {
  key: "https://vps/v1/peers/mac",
  label: "mac",
  current: false,
  machine: { kind: "peer", peer_id: "mac" },
};

const PAIRED: EnvironmentRef = { key: "https://pi.local", label: "pi.local", current: false };

test("a chat on the hub can move to every peer, and a chat on a peer to the hub and the others", () => {
  const nas: EnvironmentRef = { ...MAC, key: "https://vps/v1/peers/nas", label: "nas" };
  const fromHub = moveChoices([HUB, MAC, nas], HUB.key);
  const fromPeer = moveChoices([HUB, MAC, nas], MAC.key);

  assert.deepEqual(fromHub.kind === "ready" && fromHub.targets.map((env) => env.label), [
    "mac",
    "nas",
  ]);
  assert.deepEqual(fromPeer.kind === "ready" && fromPeer.targets.map((env) => env.label), [
    "vps",
    "nas",
  ]);
});

test("with no hub peer the action says the hub is needed", () => {
  assert.deepEqual(moveChoices([HUB], HUB.key), { kind: "unavailable", reason: HUB_NEEDED });
  assert.equal(HUB_NEEDED, "Moving needs the hub. See docs/vps-operations.md");
});

test("a direct pairing is neither a source nor a target", () => {
  const fromPaired = moveChoices([HUB, MAC, PAIRED], PAIRED.key);
  const toHubPeers = moveChoices([HUB, MAC, PAIRED], HUB.key);

  assert.equal(fromPaired.kind, "unavailable");
  assert.deepEqual(toHubPeers.kind === "ready" && toHubPeers.targets.map((env) => env.label), [
    "mac",
  ]);
});

test("an unknown source environment is unavailable, not a crash", () => {
  assert.equal(moveChoices([HUB, MAC], "https://elsewhere").kind, "unavailable");
});

test("a machine maps back to the environment the page shows it as", () => {
  assert.equal(envOfMachine([HUB, MAC], { kind: "peer", peer_id: "mac" })?.key, MAC.key);
  assert.equal(envOfMachine([HUB, MAC], { kind: "local" })?.key, HUB.key);
  assert.equal(envOfMachine([HUB], { kind: "peer", peer_id: "mac" }), null);
  assert.equal(machineLabel([HUB, MAC], { kind: "peer", peer_id: "mac" }), "mac");
  assert.equal(machineLabel([HUB], { kind: "peer", peer_id: "nas" }), "nas");
});
