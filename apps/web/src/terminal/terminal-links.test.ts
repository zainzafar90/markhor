import assert from "node:assert/strict";
import { test } from "node:test";

import { fileIndex } from "../file-links/file-link-scan.ts";
import { classifyUrl, detectLinks } from "./terminal-links.ts";

test("a url is found with its span and trailing punctuation left out", () => {
  const links = detectLinks("see https://example.com/a?b=1, ok", null);

  assert.deepEqual(links, [{ kind: "url", start: 4, end: 29, text: "https://example.com/a?b=1" }]);
});

test("loopback hosts open in the preview and others in a new tab", () => {
  assert.equal(classifyUrl("http://localhost:5173/"), "loopback");
  assert.equal(classifyUrl("http://127.0.0.1:3000"), "loopback");
  assert.equal(classifyUrl("http://[::1]:8080"), "loopback");
  assert.equal(classifyUrl("https://example.com"), "external");
  assert.equal(classifyUrl("http://localhost.evil.com"), "external");
});

test("only http and https count as links", () => {
  assert.deepEqual(detectLinks("javascript:alert(1) file:///etc/passwd", null), []);
});

test("a path inside the chat folder links with its line", () => {
  const index = fileIndex("/work/app", ["src/main.rs"]);
  const links = detectLinks("error at src/main.rs:12:3", index);

  assert.equal(links.length, 1);
  assert.equal(links[0]?.kind, "file");
  assert.equal(links[0]?.text, "src/main.rs:12:3");
});

test("a path outside the file list does not link", () => {
  const index = fileIndex("/work/app", ["src/main.rs"]);

  assert.deepEqual(detectLinks("see /etc/passwd", index), []);
});
