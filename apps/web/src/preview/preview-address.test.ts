import assert from "node:assert/strict";
import { test } from "node:test";

import { findLoopbackUrl, parseAddress, previewTarget } from "./preview-address.ts";

test("only a loopback link in a reply offers the preview, as a port and path", () => {
  assert.equal(previewTarget("http://localhost:5173/app?x=1"), "5173/app?x=1");
  assert.equal(previewTarget("http://127.0.0.1:3000"), "3000/");
  assert.equal(previewTarget("https://example.com/docs"), null);
  assert.equal(previewTarget("http://localhost:80/"), null);
  assert.equal(previewTarget("mailto:a@b.co"), null);
});

test("a bare port, a colon port and a port with a path open on this machine", () => {
  assert.deepEqual(parseAddress("5173"), { kind: "local", port: 5173, path: "/" });
  assert.deepEqual(parseAddress(":3000"), { kind: "local", port: 3000, path: "/" });
  assert.deepEqual(parseAddress("8080/app?x=1#top"), {
    kind: "local",
    port: 8080,
    path: "/app?x=1#top",
  });
});

test("loopback hosts open on this machine whatever the scheme", () => {
  assert.deepEqual(parseAddress("localhost:5173"), { kind: "local", port: 5173, path: "/" });
  assert.deepEqual(parseAddress("http://127.0.0.1:3000/x"), {
    kind: "local",
    port: 3000,
    path: "/x",
  });
  assert.deepEqual(parseAddress("http://[::1]:4000"), { kind: "local", port: 4000, path: "/" });
  assert.deepEqual(parseAddress("0.0.0.0:9000/a"), { kind: "local", port: 9000, path: "/a" });
});

test("a path alone is a path on the preview that is already open", () => {
  assert.deepEqual(parseAddress("/docs?a=1"), { kind: "local", port: null, path: "/docs?a=1" });
  assert.equal(parseAddress("//evil.example").kind, "invalid");
});

test("any other web address is for a new tab, never the gateway", () => {
  assert.deepEqual(parseAddress("https://example.com/a"), {
    kind: "external",
    url: "https://example.com/a",
  });
  assert.deepEqual(parseAddress("example.com"), { kind: "external", url: "https://example.com/" });
  assert.equal(parseAddress("http://169.254.169.254/latest").kind, "external");
});

test("ports below 1024 or past 65535 do not open", () => {
  for (const text of ["80", "localhost:22", "http://localhost", "70000", "0"]) {
    assert.equal(parseAddress(text).kind, "invalid", text);
  }
});

test("other schemes, credentials, spaces and bare words are refused with a reason", () => {
  for (const text of [
    "",
    "   ",
    "javascript:alert(1)",
    "file:///etc/passwd",
    "ftp://example.com",
    "data:text/html,hi",
    "http://user:pw@localhost:3000",
    "a b",
    "hello",
  ]) {
    const parsed = parseAddress(text);

    assert.equal(parsed.kind, "invalid", text);
    assert.ok(parsed.kind === "invalid" && parsed.reason.length > 0);
  }
});

test("the first dev server address in script output is found, colours and all", () => {
  assert.deepEqual(findLoopbackUrl("ready\n  Local: http://localhost:5173/\n"), {
    port: 5173,
    path: "/",
  });
  assert.deepEqual(findLoopbackUrl("\u001b[36mhttp://127.0.0.1:3000/app\u001b[0m"), {
    port: 3000,
    path: "/app",
  });
});

test("script output with no dev server address, an external one or a low port gives none", () => {
  assert.equal(findLoopbackUrl("compiled in 40ms"), null);
  assert.equal(findLoopbackUrl("docs at https://example.com:8080/"), null);
  assert.equal(findLoopbackUrl("http://localhost:80/"), null);
});
