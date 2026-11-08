import assert from "node:assert/strict";
import { test } from "node:test";

import { ADD_MACHINE_ADD, ADD_MACHINE_MINT, ADD_MACHINE_STEPS } from "./onboarding-copy.ts";

const command = ADD_MACHINE_STEPS[0]?.command ?? "";

test("the new machine mints its own token and pipes it over ssh to the hub", () => {
  assert.equal(ADD_MACHINE_STEPS.length, 1);
  assert.deepEqual(ADD_MACHINE_MINT.slice(0, 3), ["~/.local/bin/markhor", "device", "add"]);
  assert.ok(command.startsWith(`${ADD_MACHINE_MINT.join(" ")} | ssh `));
});

test("the remote command is quoted, so the hub expands its own home and installed path", () => {
  assert.ok(command.endsWith(` '${ADD_MACHINE_ADD.join(" ")}'`));
  assert.equal(ADD_MACHINE_ADD[0], "~/.local/bin/markhor");
  assert.deepEqual(ADD_MACHINE_ADD.slice(1, 3), ["peer", "add"]);
  assert.equal(ADD_MACHINE_ADD.at(-1), "~/.markhor");
});

test("the hub reads the token from stdin, so no token file is ever created, copied or left behind", () => {
  assert.ok(!ADD_MACHINE_ADD.includes("--token-file"));
  assert.doesNotMatch(command, / > |scp|rm |\.token|umask/);
});

test("the peer name and address are left for the user to fill in", () => {
  assert.equal(ADD_MACHINE_ADD[3], "<name>");
  assert.equal(ADD_MACHINE_ADD[4], "http://<this-machine-tailscale-ip>:7420");
});
