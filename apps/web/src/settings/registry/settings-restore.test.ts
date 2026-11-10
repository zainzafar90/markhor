import assert from "node:assert/strict";
import { test } from "node:test";

import { restoreRows } from "./settings-restore.ts";
import { settingRow } from "./settings-row-spec.ts";

test("every reset runs and only refusals are reported", async () => {
  const ran: string[] = [];
  const rows = [
    settingRow("general", "One", "", () => (ran.push("one"), true)),
    settingRow("general", "Two", "", async () => (ran.push("two"), false)),
    settingRow("general", "Three", ""),
    settingRow("general", "Four", "", () => {
      throw new Error("storage blocked");
    }),
    settingRow("general", "Five", "", async () => (ran.push("five"), true)),
  ];
  const warn = console.warn;

  console.warn = () => {};

  try {
    assert.deepEqual(await restoreRows(rows), ["Two", "Four"]);
  } finally {
    console.warn = warn;
  }

  assert.deepEqual(ran, ["one", "two", "five"]);
});

test("nothing to restore reports nothing", async () => {
  assert.deepEqual(await restoreRows([settingRow("about", "Plain")]), []);
});

const WAVE_12_KEYS = {
  "Tool calls": "markhor.tool-display",
  "Message times": "markhor.timestamp-format",
  "Send with": "markhor.send-key",
  "Snooze durations": "markhor.snooze.presets",
  Contrast: "markhor.contrast",
  "Panel animation": "markhor.panel-motion-ms",
  "Interface font": "markhor.font.ui",
  "Code font": "markhor.font.code",
  "Prompt font": "markhor.font.composer",
  "Interface size": "markhor.size.ui",
  "Prompt size": "markhor.size.prompt",
  "Code size": "markhor.size.code",
  "Font smoothing": "markhor.smoothing",
  "Chat width": "markhor.chat-width",
};

test("wave 12 rows clear their own saved keys", async () => {
  const data = new Map<string, string>();
  const storage = {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  };

  Object.assign(globalThis, { window: { localStorage: storage } });

  try {
    const { SETTINGS_ROWS } = await import("./settings-registry.ts");

    for (const [title, key] of Object.entries(WAVE_12_KEYS)) {
      const row = SETTINGS_ROWS.find((each) => each.label === title);

      data.set(key, "x");
      assert.equal(await row?.reset?.(), true, title);
      assert.equal(data.has(key), false, title);
    }

    data.set("markhor.terminal.font", "20");
    assert.equal(
      await SETTINGS_ROWS.find((each) => each.label === "Terminal size")?.reset?.(),
      true,
    );
    assert.equal(data.get("markhor.terminal.font"), "13");
  } finally {
    Reflect.deleteProperty(globalThis, "window");
  }
});

test("Appearance restore picks the fresh-device theme", async () => {
  const { themeStore } = await import("../../theme/theme-store.ts");
  const { parseThemeChoice } = await import("../../theme/theme-choice.ts");
  const { APPEARANCE_ROWS } = await import("./rows-appearance.ts");

  themeStore.choose({ kind: "dark" });
  await APPEARANCE_ROWS[0]?.reset?.();
  assert.deepEqual(themeStore.state().choice, parseThemeChoice(null));
});
