import assert from "node:assert/strict";
import { test } from "node:test";

import { assertSafeEntry, resolvePackagePath } from "./openvsx-zip-path.ts";

test("entry names with path tricks are refused", () => {
  for (const name of [
    "../evil.json",
    "extension/../../evil.json",
    "/etc/passwd",
    "C:/win.json",
    "extension\\a.json",
    "extension/a\0.json",
    "",
    "x".repeat(600),
  ]) {
    assert.throws(() => assertSafeEntry(name), /unsafe file path/, name);
  }
});

test("plain entry names pass", () => {
  assert.doesNotThrow(() => assertSafeEntry("extension/themes/dark.json"));
  assert.doesNotThrow(() => assertSafeEntry("extension/themes/"));
});

test("a theme path resolves under extension/", () => {
  assert.equal(resolvePackagePath("./themes/a.json"), "extension/themes/a.json");
  assert.equal(resolvePackagePath("themes//a.json"), "extension/themes/a.json");
});

test("an include resolves from the including file", () => {
  assert.equal(
    resolvePackagePath("../base/b.json", "extension/themes/a.json"),
    "extension/base/b.json",
  );
});

test("a path that climbs out of extension/ is refused", () => {
  assert.throws(() => resolvePackagePath("../x.json"), /unsafe file path/);
  assert.throws(() => resolvePackagePath("../../x.json", "extension/themes/a.json"), /unsafe/);
  assert.throws(() => resolvePackagePath("/abs.json"), /unsafe/);
  assert.throws(() => resolvePackagePath("..\\x.json"), /unsafe/);
});
