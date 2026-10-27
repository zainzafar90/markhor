import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

function css(file: string): string {
  return readFileSync(join(import.meta.dirname, file), "utf8");
}

function block(source: string, selector: string): string {
  const start = source.indexOf(`${selector} {`);

  assert.ok(start >= 0, `${selector} missing`);
  return source.slice(start, source.indexOf("}", start));
}

test("no width line leaves a fractional gap between phone, medium and wide", () => {
  for (const file of readdirSync(import.meta.dirname).filter((name) => name.endsWith(".css"))) {
    assert.doesNotMatch(css(file), /\((min-width: 641px|max-width: 1023px)/, file);
  }
});

test("the composer and its input are budgeted against the keyboard-reduced app height", () => {
  const composer = css("composer.css");

  assert.match(block(composer, ".composer"), /max-height: [^;]*var\(--app-height/);
  assert.match(block(composer, ".composer-input"), /max-height: [^;]*var\(--app-height/);
  assert.match(block(composer, ".composer"), /flex-direction: column/);
});

test("phone overlays follow the keyboard-reduced app height", () => {
  const sheet = css("right-pane-sheet.css");
  const shell = css("shell.css");

  assert.match(block(sheet, "  .right-pane"), /height: var\(--app-height/);
  assert.match(sheet, /max-height: [^;]*var\(--app-height/);
  assert.match(block(shell, "  .sidebar-wrap"), /height: var\(--app-height/);
  assert.match(block(shell, "  .sidebar-wrap"), /padding-bottom: env\(safe-area-inset-bottom\)/);
});

test("the drawer backdrop sits above the right pane, below the drawer", () => {
  const backdrop = /z-index: (\d+)/.exec(block(css("shell.css"), ".drawer-backdrop"));
  const pane = /z-index: (\d+)/.exec(block(css("right-pane-layout.css"), "  .right-pane"));
  const drawer = /z-index: (\d+)/.exec(block(css("sidebar-drawer.css"), "  .sidebar-wrap"));

  assert.ok(backdrop && pane && drawer);
  assert.ok(Number(backdrop[1]) > Number(pane[1]));
  assert.ok(Number(backdrop[1]) < Number(drawer[1]));
});
