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

test("the main view hands every tab opener and closer to the right pane", () => {
  const wired: [string, string][] = [
    ["onOpenDiff", "openDiff"],
    ["onOpenPr", "openPr"],
    ["onOpenFiles", "openFiles"],
    ["onCloseDiff", "closeDiff"],
    ["onClosePr", "closePr"],
    ["onCloseFiles", "closeFiles"],
  ];

  for (const [prop, opener] of wired) {
    assert.ok(MAIN.includes(`${prop}={props.panel.${opener}}`), `${prop} is not wired`);
  }
});

test("the right pane shows the file tree for files and the PR pane for pr", () => {
  assert.match(PANE, /props\.pane === "files"[\s\S]*?<FileTreePane/);
  assert.match(PANE, /props\.pane === "pr"[\s\S]*?<PrPane/);
  assert.match(PANE, /props\.pane === "panel"[\s\S]*?onOpenFiles=\{props\.onOpenFiles\}/);
  assert.match(PANE, /props\.pane === "panel"[\s\S]*?onOpenPr=\{props\.onOpenPr\}/);
});

test("the terminal tab uses the generic open and close, not a new callback pair", () => {
  assert.ok(MAIN.includes("onOpenTab={props.panel.openTab}"));
  assert.ok(MAIN.includes("onCloseTab={props.panel.closeTab}"));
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
