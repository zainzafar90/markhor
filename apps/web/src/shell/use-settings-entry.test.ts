import assert from "node:assert/strict";
import { test } from "node:test";

import { settingsEntryView } from "./use-settings-entry.ts";

test("settings opens on the open chat's server and project", () => {
  assert.deepEqual(settingsEntryView("env-a", "proj-1"), {
    kind: "settings",
    section: null,
    envKey: "env-a",
    projectId: "proj-1",
  });
});

test("settings opens unscoped without a chat", () => {
  assert.deepEqual(settingsEntryView(null, null), {
    kind: "settings",
    section: null,
    envKey: null,
    projectId: null,
  });
});
