import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import {
  DIFF_COLUMN_MIN_PX,
  PANEL_COLUMN_MIN_PX,
  PHONE_MAX_PX,
  SIDEBAR_COLUMN_MIN_PX,
} from "../shell/use-shell-width.ts";

function css(file: string): string {
  return readFileSync(join(import.meta.dirname, file), "utf8");
}

test("CSS and JS draw the same width lines, or the drawer and panel memory disagree with the screen", () => {
  const drawer = css("sidebar-drawer.css");
  const pane = css("right-pane-layout.css");

  assert.ok(drawer.includes(`(min-width: ${PHONE_MAX_PX + 1}px)`));
  assert.ok(drawer.includes(`(max-width: ${SIDEBAR_COLUMN_MIN_PX - 1}px)`));
  assert.ok(pane.includes(`(min-width: ${PHONE_MAX_PX + 1}px)`));
  assert.ok(pane.includes(`(min-width: ${PANEL_COLUMN_MIN_PX}px)`));
  assert.ok(pane.includes(`(min-width: ${DIFF_COLUMN_MIN_PX}px)`));
  assert.ok(css("shell.css").includes(`(max-width: ${PHONE_MAX_PX}px)`));
});

test("the panel line leaves the chat its floor beside the sidebar and panel", () => {
  const tokens = css("tokens.css");
  const px = (name: string): number => {
    const found = new RegExp(`--${name}: (\\d+)px;`).exec(tokens);

    assert.ok(found, `token --${name} missing`);
    return Number(found[1]);
  };
  const needed = px("rail-width") + px("sidebar-width") + px("chat-floor") + px("panel-width");

  assert.ok(PANEL_COLUMN_MIN_PX >= needed, `${PANEL_COLUMN_MIN_PX} < ${needed}`);
});
