import assert from "node:assert/strict";
import { test } from "node:test";

import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";

function words(text: string): string[] {
  return text.match(/'[^']*'|\S+/g) ?? [];
}

function pipeline(): { mint: string[]; ssh: string[]; add: string[] } {
  assert.equal(ADD_MACHINE_STEPS.length, 1);

  const stages = (ADD_MACHINE_STEPS[0]?.command ?? "").split(" | ");

  assert.equal(stages.length, 2);

  const ssh = words(stages[1] ?? "");

  return {
    mint: words(stages[0] ?? ""),
    ssh,
    add: words((ssh.at(2) ?? "").replaceAll("'", "")),
  };
}

test("the new machine mints its own token and sends it over the ssh it already has to the hub", () => {
  const { mint, ssh } = pipeline();

  assert.deepEqual(mint.slice(0, 3), ["~/.local/bin/markhor", "device", "add"]);
  assert.equal(ssh[0], "ssh");
  assert.equal(ssh.length, 3);
});

test("the remote command is quoted, so the hub expands its own home and installed path", () => {
  const { ssh } = pipeline();

  assert.match(ssh[2] ?? "", /^'~\/\.local\/bin\/markhor peer add .*--data-dir ~\/\.markhor'$/);
});

test("the hub reads the token from stdin, so no token file is ever created, copied or left behind", () => {
  const { add } = pipeline();
  const command = ADD_MACHINE_STEPS.map((each) => each.command).join("\n");

  assert.deepEqual(add.slice(0, 3), ["~/.local/bin/markhor", "peer", "add"]);
  assert.ok(!add.includes("--token-file"));
  assert.doesNotMatch(command, / > |scp|rm |\.token|umask/);
});

test("the peer name and address are left for the user to fill in", () => {
  const { add } = pipeline();

  assert.equal(add[3], "<name>");
  assert.equal(add[4], "http://<this-machine-tailscale-ip>:7420");
});
