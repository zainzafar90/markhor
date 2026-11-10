import assert from "node:assert/strict";
import { test } from "node:test";

import { actionItems } from "../palette-actions.ts";
import { captureActionItem } from "./palette-capture-action.ts";

test("capture needs an open chat", () => {
  assert.equal(captureActionItem(false).disabled, true);
  assert.equal(captureActionItem(true).disabled, false);
});

function captureKeys(canCapture: boolean, panel: "open" | "unavailable"): string[] {
  return actionItems({
    hasProjects: true,
    panel,
    canCapture,
    newChatKeys: "",
    projectSearchKeys: "",
    chat: null,
  })
    .filter((item) => item.key === "action:capture-window")
    .map((item) => item.label);
}

test("capture is listed only where the shell can capture", () => {
  assert.deepEqual(captureKeys(true, "open"), ["Screenshot a window"]);
  assert.deepEqual(captureKeys(false, "open"), []);
});

test("listed capture is disabled without an open chat", () => {
  const item = actionItems({
    hasProjects: true,
    panel: "unavailable",
    canCapture: true,
    newChatKeys: "",
    projectSearchKeys: "",
    chat: null,
  }).find((each) => each.key === "action:capture-window");

  assert.equal(item?.disabled, true);
});
