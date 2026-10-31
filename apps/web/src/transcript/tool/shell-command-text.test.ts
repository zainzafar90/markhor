import assert from "node:assert/strict";
import { test } from "node:test";

import { innerCommand } from "./shell-command-text.ts";

test("a login shell wrapper shows the command inside", () => {
  assert.equal(innerCommand('/bin/bash -lc "pnpm test"'), "pnpm test");
  assert.equal(innerCommand("/bin/zsh -lc 'git status -s'"), "git status -s");
  assert.equal(innerCommand("bash -c ls"), "ls");
});

test("escaped quotes inside the wrapper are restored", () => {
  assert.equal(innerCommand('/bin/bash -lc "echo \\"hi\\""'), 'echo "hi"');
});

test("a plain command passes through", () => {
  assert.equal(innerCommand("pnpm test"), "pnpm test");
  assert.equal(innerCommand("bashful --help"), "bashful --help");
  assert.equal(innerCommand("sh"), "sh");
});
