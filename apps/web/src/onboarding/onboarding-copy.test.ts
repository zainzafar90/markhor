import assert from "node:assert/strict";
import { test } from "node:test";

import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";

function words(text: string): string[] {
  return text.match(/'[^']*'|\S+/g) ?? [];
}

function pipeline(): { mint: string[]; remote: string[]; add: string[] } {
  assert.equal(ADD_MACHINE_STEPS.length, 1);

  const stages = (ADD_MACHINE_STEPS[0]?.command ?? "").split(" | ");

  assert.equal(stages.length, 2);

  const mint = words(stages[0] ?? "");

  return {
    mint,
    remote: words((mint.at(2) ?? "").replaceAll("'", "")),
    add: words(stages[1] ?? ""),
  };
}

test("the new machine mints the token over ssh, so it is never typed or copied by hand", () => {
  const { mint, remote } = pipeline();

  assert.equal(mint[0], "ssh");
  assert.equal(mint.length, 3);
  assert.deepEqual(remote.slice(0, 3), ["zenro", "device", "add"]);
});

test("the remote data dir is quoted, so the new machine expands it and not the hub", () => {
  const { mint } = pipeline();

  assert.match(mint[2] ?? "", /^'.*--data-dir ~\/\.zenro'$/);
});

test("the hub reads the token from stdin, so no token file is ever created, copied or left behind", () => {
  const { add } = pipeline();
  const command = ADD_MACHINE_STEPS.map((each) => each.command).join("\n");

  assert.deepEqual(add.slice(0, 3), ["zenro", "peer", "add"]);
  assert.ok(!add.includes("--token-file"));
  assert.doesNotMatch(command, / > |scp|rm |\.token|umask/);
});

test("the peer name and address are left for the user to fill in", () => {
  const { add } = pipeline();

  assert.equal(add[3], "<name>");
  assert.equal(add[4], "http://<tailscale-ip>:7420");
});
