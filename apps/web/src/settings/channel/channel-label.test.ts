import assert from "node:assert/strict";
import { test } from "node:test";

import { buildChannel, channelPillLabel } from "./channel-label.ts";

test("dev wins over version", () => {
  assert.equal(buildChannel("1.0.0-nightly.3", true), "dev");
});

test("nightly comes from the prerelease tag", () => {
  assert.equal(buildChannel("1.0.0-nightly.3", false), "nightly");
  assert.equal(buildChannel("1.0.0-nightly", false), "nightly");
});

test("plain and other prerelease versions are stable", () => {
  assert.equal(buildChannel("0.0.1", false), "stable");
  assert.equal(buildChannel("1.0.0-nightlyish", false), "stable");
});

test("stable shows no pill", () => {
  assert.equal(channelPillLabel("stable"), null);
  assert.equal(channelPillLabel("dev"), "Dev");
  assert.equal(channelPillLabel("nightly"), "Nightly");
});
