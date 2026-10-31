import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

for (const [file, selector] of [
  ["deck-approval.css", ".deck-ask-text"],
  ["../wall/deck-wall.css", ".wall-tile-question"],
  ["../peek/deck-peek.css", ".peek-ask-text"],
]) {
  test(`${selector} exposes complete approval text before decisions`, () => {
    const css = readFileSync(new URL(file!, import.meta.url), "utf8");
    const rules = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter((match) =>
      match[1]!.split(",").some((part) => part.trim() === selector),
    );

    assert.ok(rules.length > 0);
    assert.ok(rules.every((match) => !/line-clamp|overflow:\s*hidden/.test(match[2]!)));
    assert.ok(rules.some((match) => /overflow-wrap:\s*anywhere/.test(match[2]!)));
  });
}
