import assert from "node:assert/strict";
import { test } from "node:test";

import { isTestFile } from "./diff-test-file.ts";

test("names and folders that mark tests", () => {
  for (const path of [
    "src/a.test.ts",
    "src/a.spec.tsx",
    "pkg/a_test.go",
    "tests/test_a.py",
    "app/conftest.py",
    "web/__tests__/a.ts",
    "crates/x/tests/store.rs",
    "src/__snapshots__/a.snap",
    "src/user.fixtures.json",
    "src/mocks/handlers.ts",
    "app/FooTest.java",
    "win\\tests\\a.ts",
  ]) {
    assert.equal(isTestFile(path), true, path);
  }
});

test("source files stay", () => {
  for (const path of [
    "src/a.ts",
    "src/attest.ts",
    "app/Latest.java",
    "src/contest/run.ts",
    "README.md",
    "src/testing-library.ts",
  ]) {
    assert.equal(isTestFile(path), false, path);
  }
});
