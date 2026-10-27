import assert from "node:assert/strict";
import { test } from "node:test";

import type { ModelChoice } from "./model-choices.ts";
import { canStar, createInflight, favouritesFirst, withFavourite } from "./model-favourites.ts";

const choice = (id: string): ModelChoice => ({ id, label: id, hint: null });
const CHOICES = ["default", "opus", "sonnet", "haiku"].map(choice);

test("favourites move first and keep the list order, so starring never shuffles the rest", () => {
  const favourites = [
    { harness: "claude", model: "haiku" },
    { harness: "claude", model: "opus" },
  ] as const;
  const ids = favouritesFirst(CHOICES, favourites, "claude").map((each) => each.id);

  assert.deepEqual(ids, ["opus", "haiku", "default", "sonnet"]);
});

test("another agent's favourites do not reorder this agent's models", () => {
  const ids = favouritesFirst(CHOICES, [{ harness: "codex", model: "opus" }], "claude").map(
    (each) => each.id,
  );

  assert.deepEqual(ids, ["default", "opus", "sonnet", "haiku"]);
});

test("setting the same desired state twice is a no-op, so two devices never cancel", () => {
  const star = { harness: "claude", model: "opus", favourite: true } as const;
  const once = withFavourite([], star);

  assert.deepEqual(withFavourite(once, star), once);
  assert.deepEqual(withFavourite(once, { ...star, favourite: false }), []);
  assert.deepEqual(withFavourite([], { ...star, favourite: false }), []);
});

test("a starred custom model stays in the menu though the agent does not list it", () => {
  const favourites = [
    { harness: "claude", model: "my-fine-tune" },
    { harness: "codex", model: "other" },
  ] as const;
  const ids = favouritesFirst(CHOICES, favourites, "claude").map((each) => each.id);

  assert.deepEqual(ids, ["my-fine-tune", "default", "opus", "sonnet", "haiku"]);
});

test("while two stars are in flight, only the last reply may replace the list", () => {
  const inflight = createInflight();

  inflight.start();
  inflight.start();

  assert.equal(inflight.settle(), false);
  assert.equal(inflight.settle(), true);
});

test("the default alias cannot be starred", () => {
  assert.equal(canStar("default"), false);
  assert.equal(canStar("opus"), true);
});
