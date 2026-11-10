import assert from "node:assert/strict";
import { test } from "node:test";

import { memoryStorage } from "../../send/send-test-kit.ts";
import { checkHome, homeText, readHome } from "./preview-home-store.ts";

test("a port, a localhost address and a path are accepted", () => {
  assert.deepEqual(checkHome(" 3000 "), { kind: "ok", stop: { port: 3000, path: "/" } });
  assert.deepEqual(checkHome("http://localhost:5173/app"), {
    kind: "ok",
    stop: { port: 5173, path: "/app" },
  });
});

test("empty text clears", () => {
  assert.deepEqual(checkHome("  "), { kind: "empty" });
});

test("other schemes, external hosts and low ports are refused", () => {
  for (const bad of ["ftp://localhost:3000", "javascript:alert(1)", "https://example.com", "80"]) {
    assert.equal(checkHome(bad).kind, "invalid", bad);
  }

  assert.equal(checkHome("/docs").kind, "invalid");
  assert.equal(checkHome(`3000/${"a".repeat(300)}`).kind, "invalid");
});

test("a stored home is read back and a bad one reads as none", () => {
  const storage = memoryStorage();

  assert.equal(readHome(storage), null);
  storage.setItem("markhor.preview.home", homeText({ port: 4000, path: "/x" }));
  assert.deepEqual(readHome(storage), { port: 4000, path: "/x" });
  storage.setItem("markhor.preview.home", "javascript:alert(1)");
  assert.equal(readHome(storage), null);
  assert.equal(readHome(null), null);
});

test("an address that outgrows the cap once stored is refused", () => {
  const input = `3000/${"a".repeat(194)}`;

  assert.equal(input.length <= 200, true);
  assert.equal(checkHome(input).kind, "invalid");

  const ok = checkHome("3000/short");

  assert.equal(ok.kind, "ok");

  if (ok.kind === "ok") {
    const storage = memoryStorage();

    storage.setItem("markhor.preview.home", homeText(ok.stop));
    assert.deepEqual(readHome(storage), ok.stop);
  }
});

test("an address that grows when normalised is refused, not lost", () => {
  assert.equal(checkHome(`3000?${"a".repeat(185)}`).kind, "invalid");

  const fits = checkHome(`3000?${"a".repeat(184)}`);
  const storage = memoryStorage();

  assert.equal(fits.kind, "ok");

  if (fits.kind === "ok") {
    storage.setItem("markhor.preview.home", homeText(fits.stop));
    assert.deepEqual(readHome(storage), fits.stop);
  }
});
