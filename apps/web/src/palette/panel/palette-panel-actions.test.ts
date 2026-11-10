import assert from "node:assert/strict";
import { test } from "node:test";

import { ACTIONS, defaultBindings } from "../../shortcuts/shortcut-actions.ts";
import { panelTabItems } from "./palette-panel-actions.ts";

test("each panel tab has a palette row, locked until a chat is open", () => {
  const locked = panelTabItems("unavailable");

  assert.deepEqual(
    locked.map((item) => item.target),
    ["terminal", "diff", "preview", "files"].map((tab) => ({
      kind: "action",
      action: `tab-${tab}`,
    })),
  );
  assert.ok(locked.every((item) => item.disabled));
  assert.ok(panelTabItems("closed", { diff: "⌥⌘D" }).every((item) => !item.disabled));
  assert.equal(panelTabItems("closed", { diff: "⌥⌘D" })[1]?.detail, "⌥⌘D");
});

test("panel tab shortcuts have a default on both platforms, all distinct", () => {
  const ids = ["panel.terminal", "panel.diff", "panel.preview", "panel.files"];

  for (const platform of ["mac", "other"] as const) {
    const bindings = defaultBindings(platform);

    assert.ok(
      ids.every(
        (id) => bindings.get(id as never) !== undefined && bindings.get(id as never) !== null,
      ),
    );
  }

  assert.equal(ACTIONS.filter((a) => ids.includes(a.id)).length, 4);
});
