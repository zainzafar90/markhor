import assert from "node:assert/strict";
import { test } from "node:test";

import { pasteText, sanitizePaste } from "./terminal-paste.ts";

test("control bytes are stripped so a paste cannot send an escape sequence", () => {
  assert.equal(sanitizePaste("a\x1b[31mb\x07c\x00d"), "a[31mbcd");
});

test("tab and newline are kept", () => {
  assert.equal(sanitizePaste("a\tb\nc"), "a\tb\rc");
});

test("every line feed becomes a carriage return, CRLF included", () => {
  assert.equal(sanitizePaste("one\r\ntwo\nthree"), "one\rtwo\rthree");
});

test("delete and C1 controls are stripped", () => {
  assert.equal(sanitizePaste("a\x7fb\u0085c\u009bd"), "abcd");
});

test("bracketed paste wraps the text so the shell does not run it line by line", () => {
  assert.equal(pasteText("ls\nrm", true), "\x1b[200~ls\rrm\x1b[201~");
});

test("a paste cannot close the bracket early", () => {
  assert.equal(pasteText("a\x1b[201~b", true), "\x1b[200~a[201~b\x1b[201~");
});

test("plain paste is not wrapped", () => {
  assert.equal(pasteText("ls", false), "ls");
});
