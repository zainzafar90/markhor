import assert from "node:assert/strict";
import { test } from "node:test";

import { agentToolsView } from "./agent-tools-model.ts";

const READY = { enabled: true, show: true, loadError: null, saving: false, saveError: null };

test("a loaded setting is shown as it is and can be changed", () => {
  const view = agentToolsView(READY);

  assert.deepEqual(view, {
    enabled: true,
    show: true,
    disabled: false,
    status: null,
    problem: null,
  });
});

test("a setting still loading is locked and says so, so it never looks off", () => {
  const view = agentToolsView({ ...READY, enabled: undefined, show: undefined });

  assert.equal(view.disabled, true);
  assert.equal(view.status, "Loading…");
  assert.equal(view.problem, null);
});

test("a setting that failed to load stays locked and shows the failure", () => {
  const view = agentToolsView({
    ...READY,
    enabled: undefined,
    show: undefined,
    loadError: "offline",
  });

  assert.equal(view.disabled, true);
  assert.equal(view.status, null);
  assert.equal(view.problem, "offline");
});

test("a save in flight locks the switch so a second click cannot race it", () => {
  const view = agentToolsView({ ...READY, saving: true });

  assert.equal(view.disabled, true);
  assert.equal(view.status, "Saving…");
});

test("a failed save keeps the old value and shows the failure", () => {
  const view = agentToolsView({ ...READY, enabled: false, saveError: "not_found: gone" });

  assert.equal(view.enabled, false);
  assert.equal(view.disabled, false);
  assert.equal(view.problem, "not_found: gone");
});

test("show is shown on its own, apart from enabled", () => {
  const view = agentToolsView({ ...READY, enabled: false, show: true });

  assert.equal(view.enabled, false);
  assert.equal(view.show, true);
});
