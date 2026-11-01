import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import {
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

  assert.ok(drawer.includes(`(width > ${PHONE_MAX_PX}px)`));
  assert.ok(drawer.includes(`(width < ${SIDEBAR_COLUMN_MIN_PX}px)`));
  assert.ok(pane.includes(`(width > ${PHONE_MAX_PX}px)`));
  assert.ok(pane.includes(`(min-width: ${PANEL_COLUMN_MIN_PX}px)`));
  assert.ok(css("shell.css").includes(`(max-width: ${PHONE_MAX_PX}px)`));
});

test("the panel line leaves the chat its floor beside the sidebar and panel", () => {
  const tokens = css("tokens.css");
  const px = (name: string): number => {
    const found = new RegExp(`--${name}: (\\d+)px;`).exec(tokens);

    assert.ok(found, `token --${name} missing`);
    return Number(found[1]);
  };
  const panel = px("chat-floor") + px("panel-width");

  assert.ok(PANEL_COLUMN_MIN_PX >= px("rail-width") + panel);
  assert.ok(SIDEBAR_COLUMN_MIN_PX >= px("sidebar-width") + panel);
});

test("the pane can resize wherever it is a column, or a drag stores a zero width", () => {
  const handle = readFileSync(
    join(import.meta.dirname, "../shell/shell-resize-handle.css"),
    "utf8",
  );

  assert.ok(
    handle.includes(`(width >= ${PANEL_COLUMN_MIN_PX}px) and (width < ${SIDEBAR_COLUMN_MIN_PX}px)`),
  );
});
