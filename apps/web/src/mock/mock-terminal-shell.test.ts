import assert from "node:assert/strict";
import { test } from "node:test";

import { MOCK_PROMPT, newMockShell, stepMockShell } from "./mock-terminal-shell.ts";

function type(text: string) {
  return stepMockShell(newMockShell(), text);
}

test("typed characters echo back so the pane shows what was typed", () => {
  assert.equal(type("ls").output, "ls");
});

test("Enter runs the command and prints a fresh prompt", () => {
  const step = type("echo hi\r");

  assert.equal(step.output, `echo hi\r\nhi\r\n${MOCK_PROMPT}`);
});

test("an unknown command says so instead of printing nothing", () => {
  assert.match(type("nope\r").output, /nope: command not found/);
});

test("backspace erases one typed character", () => {
  const step = type("lx\x7f");

  assert.equal(step.output, "lx\b \b");
  assert.equal(step.shell.line, "l");
});

test("Ctrl-C drops the line and shows a new prompt", () => {
  const step = type("abc\x03");

  assert.equal(step.shell.line, "");
  assert.match(step.output, /\^C\r\n/);
});

test("escape sequences from arrow keys are not echoed as text", () => {
  assert.equal(type("\x1b[A").output, "");
});

test("exit ends the shell", () => {
  assert.equal(type("exit\r").exited, true);
});
