import assert from "node:assert/strict";
import test from "node:test";

import type { SettingsScope } from "../settings-scope.ts";
import { storageNotice } from "./settings-storage-notice.ts";

const scope = (envKey: string | null): SettingsScope => ({
  envKey,
  projectId: null,
  chat: null,
  showView() {},
  goTo() {},
  showTerminal() {},
});

test("device sections say device, server sections say server", () => {
  assert.match(storageNotice("appearance", scope(null)) ?? "", /this device/);
  assert.match(storageNotice("agents", scope(null)) ?? "", /Saved on the server/);
  assert.match(storageNotice("worktrees", scope("a")) ?? "", /selected server/);
  assert.equal(storageNotice("about", scope(null)), null);
});
