import assert from "node:assert/strict";
import { test } from "node:test";

import {
  optionActions,
  optionChange,
  optionShownOn,
  optionSupported,
  optionValue,
} from "./agent-options.ts";

test("fast mode is offered on Opus 4.5 and later only, as Claude", () => {
  for (const model of [
    "opus",
    "opus[1m]",
    "claude-opus-4-5",
    "claude-opus-4-5-20251101",
    "claude-opus-5",
  ]) {
    assert.equal(optionSupported("claude", model, "fast_mode"), true, model);
  }

  for (const model of [
    "claude-opus-4-1",
    "claude-opus-4-20250514",
    "sonnet",
    "default",
    "opusplan",
  ]) {
    assert.equal(optionSupported("claude", model, "fast_mode"), false, model);
  }

  assert.equal(optionSupported("codex", "opus", "fast_mode"), false);
});

test("the thinking switch is offered on Haiku 4.5 only", () => {
  assert.equal(optionSupported("claude", "claude-haiku-4-5-20251001", "thinking"), true);
  assert.equal(optionSupported("claude", "haiku", "thinking"), false);
  assert.equal(optionSupported("claude", "opus", "thinking"), false);
});

test("unset options show the agent default: fast off, thinking on", () => {
  assert.equal(optionValue(undefined, "fast_mode"), "default");
  assert.equal(optionValue({ thinking: false }, "thinking"), "off");
  assert.equal(optionShownOn("fast_mode", "default"), false);
  assert.equal(optionShownOn("thinking", "default"), true);
  assert.equal(optionShownOn("thinking", "off"), false);
});

test("a change names only its own option", () => {
  assert.deepEqual(optionChange("thinking", "off", 7), {
    fast_mode: null,
    thinking: false,
    expected_settings_revision: 7,
  });
  assert.equal(optionChange("fast_mode", "on", 1).fast_mode, true);
});

test("picker rows show only supported options and flip the shown state", () => {
  const picked: string[] = [];
  const setting = (shown: string) => ({ shown, choose: (value: string) => picked.push(value) });
  const settings = { fast_mode: setting("default"), thinking: setting("default") };
  const rows = optionActions("claude", "opus", settings);

  assert.deepEqual(
    rows.map((row) => [row.id, row.label, row.checked]),
    [["fast_mode", "Fast mode", false]],
  );
  rows[0]?.run();
  assert.deepEqual(picked, ["on"]);
  assert.deepEqual(optionActions("claude", "sonnet", settings), []);
});
