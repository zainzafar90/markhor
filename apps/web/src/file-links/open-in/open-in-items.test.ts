import assert from "node:assert/strict";
import { test } from "node:test";

import { openInItems } from "./open-in-items.ts";

test("open in lists viewer then each editor and runs the pick", () => {
  const calls: string[] = [];
  const items = openInItems({
    viewer: () => calls.push("viewer"),
    editor: (editor) => calls.push(editor),
  });

  assert.deepEqual(
    items.map((item) => item.label),
    ["Open in viewer", "Open in VS Code", "Open in Cursor", "Open in Zed"],
  );

  items.forEach((item) => item.run?.());
  assert.deepEqual(calls, ["viewer", "vscode", "cursor", "zed"]);
});

test("open in lists only the offered editors", () => {
  const items = openInItems({ viewer: () => {}, editor: () => {}, offered: ["zed"] });

  assert.deepEqual(
    items.map((item) => item.label),
    ["Open in viewer", "Open in Zed"],
  );
});
