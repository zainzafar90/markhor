import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readModelsReply } from "./agent/model-list-contract.ts";

const LEGACY_DIR = new URL("../../../../crates/contract/fixtures/legacy/", import.meta.url);

function legacy(file: string): unknown {
  return JSON.parse(readFileSync(new URL(file, LEGACY_DIR), "utf8"));
}

test("a model list without a window reads as unknown", () => {
  const reply = readModelsReply(legacy("reply-models-before-window.json"));

  assert.equal(reply.agents[0]?.models?.[0]?.context_window, null);
  assert.equal(reply.agents[0]?.models?.[0]?.accepts_images, null);
});
