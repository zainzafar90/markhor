import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

function source(path: string): string {
  return readFileSync(new URL(path, import.meta.url), "utf8");
}

const FRAME = source("./preview-frame.tsx");
const PANE = source("../shell/right-pane.tsx");
const SURFACE = source("../terminal/terminal-surface.tsx");
const TABS = source("../shell/panel-tab-model.ts");
const DETAILS = source("../details/details-panel.tsx");
const MAIN = source("../shell/main-content.tsx");

test("the frame is sandboxed with no top navigation, no permissions and no referrer", () => {
  const sandbox = /const SANDBOX =\s*"([^"]+)"/.exec(FRAME)?.[1] ?? "";
  const allowed = sandbox.split(" ");

  assert.deepEqual(allowed.toSorted(), [
    "allow-forms",
    "allow-popups",
    "allow-popups-to-escape-sandbox",
    "allow-same-origin",
    "allow-scripts",
  ]);
  assert.ok(!sandbox.includes("top-navigation"));
  assert.match(FRAME, /allow=""/);
  assert.match(FRAME, /referrerPolicy="no-referrer"/);
});

test("the frame is only ever given a checked address, never markup from the server", () => {
  assert.doesNotMatch(FRAME, /srcDoc|srcdoc|innerHTML/i);
});

test("a frame stays hidden until it paints, so a dark app never flashes white", () => {
  assert.match(source("../styles/preview.css"), /\.preview-frame \{[^}]*opacity: 0/);
  assert.match(FRAME, /data-revealed=\{revealed\}/);
});

test("the open page outlives a panel tab, even while another pane loads", () => {
  assert.match(PANE, /<\/Suspense>\s*\{terminalKept &&/);
  assert.match(PANE, /\{previewKept &&/);
  assert.match(PANE, /hidden=\{props\.pane !== "preview"\}/);
});

test("a hidden preview stops scanning the machine", () => {
  assert.match(source("./preview-queries.ts"), /enabled,\n/);
  assert.match(source("./use-preview-pane.ts"), /pace, !hidden\)/);
});

test("a stopped server opens again instead of reusing its dead slot", () => {
  assert.match(source("./use-preview-pane.ts"), /gone === null \? openPort : null/);
});

test("the preview tab uses the generic open and close, not a new callback pair", () => {
  assert.ok(MAIN.includes("onOpenTab={props.panel.openTab}"));
  assert.doesNotMatch(MAIN, /openPreview|closePreview/);
  assert.match(PANE, /\{previewKept &&[\s\S]*?<PreviewPane/);
  assert.match(TABS, /id: "preview"/);
  assert.match(PANE, /onOpenTab\(id\)/);
});

test("terminal links to a dev server and script output both open the preview pane", () => {
  assert.match(SURFACE, /useTerminalLinks\(props\.onOpenPreview\)/);
  assert.doesNotMatch(SURFACE, /window\.open/);
  assert.match(PANE, /onOpenPreview=\{openPreview\}/);
  assert.match(DETAILS, /onOpenPreview=\{props\.onOpenPreview\}/);
});

test("a loopback link in a reply opens the preview pane through the shell", () => {
  assert.match(source("../markdown/blocks/markdown-inline-view.tsx"), /usePreviewOpener\(\)/);
  assert.match(MAIN, /PreviewOpenerContext\.Provider/);
  assert.match(PANE, /onIntentUsed=\{props\.onAddressUsed\}/);
});

test("preview code never reads the access token", () => {
  for (const file of [
    "./use-preview-view.ts",
    "./use-preview-pane.ts",
    "./preview-api.ts",
    "./preview-frame.tsx",
    "./preview-browser-tab.ts",
  ]) {
    assert.doesNotMatch(source(file), /auth-token|localStorage|sessionStorage/, file);
  }
});
