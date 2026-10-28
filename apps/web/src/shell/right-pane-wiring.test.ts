import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

function source(path: string): string {
  return readFileSync(new URL(path, import.meta.url), "utf8");
}

const MAIN = source("./main-content.tsx");
const PANE = source("./right-pane.tsx");
const SESSION = source("../git/session-panel.tsx");
const CARD = source("../git/changes-card.tsx");

test("the main view hands the generic tab opener and closer to the right pane", () => {
  assert.ok(MAIN.includes("onOpenTab={props.panel.openTab}"));
  assert.ok(MAIN.includes("onCloseTab={props.panel.closeTab}"));
  assert.doesNotMatch(MAIN, /openDiff|closeDiff|openPr\b|closePr|openFiles|closeFiles/);
});

test("the right pane shows the file tree for files and the PR pane for pr", () => {
  assert.match(PANE, /props\.pane === "files"[\s\S]*?<FileTreePane/);
  assert.match(PANE, /props\.pane === "pr"[\s\S]*?<PrPane/);
  assert.match(PANE, /props\.pane === "panel"[\s\S]*?props\.onOpenTab\("files"\)/);
  assert.match(PANE, /props\.pane === "panel"[\s\S]*?props\.onOpenTab\("pr"\)/);
});

test("the terminal tab uses the generic open and close, not a new callback pair", () => {
  assert.doesNotMatch(MAIN, /openTerminal|closeTerminal/);
  assert.match(PANE, /props\.pane === "terminal"[\s\S]*?<TerminalPane/);
  assert.match(PANE, /props\.onCloseTab\("terminal"\)/);
  assert.match(SESSION, /props\.onOpenTab\("terminal"\)/);
});

test("the Files button in the session panel calls the opener and the PR chip is passed down", () => {
  assert.match(SESSION, /onClick=\{props\.onOpenFiles\}[\s\S]*?Files/);
  assert.match(SESSION, /onOpenPr=\{props\.onOpenPr\}/);
  assert.match(CARD, /onOpenPr=\{props\.onOpenPr\}/);
});

test("an open drawer makes the right pane inert, not only the main view", () => {
  assert.match(MAIN, /<RightPane[\s\S]*?inert=\{props\.inert\}/);
  assert.match(PANE, /className="right-pane"[\s\S]*?inert=\{props\.inert\}/);
});
