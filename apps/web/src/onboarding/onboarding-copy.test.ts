import assert from "node:assert/strict";
import { test } from "node:test";

import { ADD_MACHINE_STEPS } from "./onboarding-copy.ts";

const commands = ADD_MACHINE_STEPS.map((each) => each.command);

test("the token file is created private, so no other user can read the credential", () => {
  const minting = commands.filter((command) => command.includes("> hub.token"));

  assert.equal(minting.length, 1);
  assert.match(minting[0] ?? "", /umask 077/);
});

test("the token reaches the hub over a private channel, not a shared folder", () => {
  assert.ok(commands.some((command) => command.startsWith("scp hub.token ")));
});

test("the steps end by deleting the token file, since it stays valid until revoked", () => {
  const last = ADD_MACHINE_STEPS.at(-1);

  assert.match(last?.command ?? "", /^rm hub\.token$/);
  assert.match(last?.label ?? "", /both/i);
});
