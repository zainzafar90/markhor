import assert from "node:assert/strict";
import { test } from "node:test";

import type { Page } from "playwright";

import { settle } from "./check-harness.ts";

const PAGE = {} as Page;

test("a check that returns passes", async () => {
  const row = await settle({ name: "fine", run: async () => undefined }, PAGE, "chromium");

  assert.deepEqual(row, { name: "fine", engine: "chromium", pass: true, detail: "ok" });
});

const broken = async () => {
  throw new Error("dialog missing\nlong call log");
};

test("a check that throws fails with its first line", async () => {
  const row = await settle({ name: "broken", run: broken }, PAGE, "webkit");

  assert.equal(row.pass, false);
  assert.equal(row.detail, "dialog missing");
});
