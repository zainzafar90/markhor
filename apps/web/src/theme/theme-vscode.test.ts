import assert from "node:assert/strict";
import { test } from "node:test";

import { BUILT_IN_THEMES, DARK_THEME } from "./theme-builtins.ts";
import { parseJsonc } from "./theme-jsonc.ts";
import { namedThemes } from "./theme-named.ts";
import { importVsCodeTheme, MAX_THEME_BYTES } from "./theme-vscode.ts";

const CANDIDATES = [...BUILT_IN_THEMES, ...namedThemes()];

function imported(source: string, fileName: string | null = null) {
  const result = importVsCodeTheme(source, fileName, CANDIDATES);

  assert.equal(result.kind, "ok", result.kind === "invalid" ? result.message : "");
  return result.kind === "ok" ? result : null;
}

test("JSONC: comments and trailing commas go, strings stay intact", () => {
  const parsed = parseJsonc(`{
    // a line comment
    "url": "https://x.dev/a//b", /* block */ "list": [1, 2,],
    "s": "a, }",
  }`);

  assert.deepEqual(parsed, {
    kind: "ok",
    value: { url: "https://x.dev/a//b", list: [1, 2], s: "a, }" },
  });
  assert.equal(parseJsonc("{ nope").kind, "invalid");
});

test("maps colors keys onto roles and flattens translucent surfaces", () => {
  const result = imported(`{
    "name": "Night Test", "type": "dark",
    "colors": {
      "editor.background": "#101010", "foreground": "#eeeeee",
      "list.hoverBackground": "#ffffff20", "editor.selectionBackground": "#264f7880",
    },
  }`);

  assert.equal(result?.theme.label, "Night Test");
  assert.equal(result?.theme.name, "custom-night-test");
  assert.equal(result?.theme.scheme, "dark");
  assert.equal(result?.theme.colors.bg, "#101010");
  assert.equal(result?.theme.colors.text, "#eeeeee");
  assert.equal(result?.theme.colors["bg-hover"], "#2e2e2e");
  assert.equal(result?.theme.colors.selection, "#264f7880");
});

test("missing roles come from the nearest built-in of the same scheme", () => {
  const result = imported(`{ "colors": { "editor.background": "#1e1e2f" } }`);

  assert.equal(result?.fallback.name, "catppuccin-mocha");
  assert.equal(result?.theme.colors["tone-green"], result?.fallback.colors["tone-green"]);
  assert.equal(result?.theme.scheme, "dark");
  assert.equal(imported(`{ "colors": { "editor.background": "#fdfdfd" } }`)?.theme.scheme, "light");
});

test("token scopes and semantic colours fill syntax roles; later rules win", () => {
  const result = imported(`{
    "type": "dark",
    "tokenColors": [
      { "scope": "comment", "settings": { "foreground": "#777777" } },
      { "scope": ["keyword.control", "keyword.operator"], "settings": { "foreground": "#ff00ff" } },
      { "scope": "comment.line", "settings": { "foreground": "#888888" } },
    ],
    "semanticTokenColors": { "function": "#00ff00", "type": { "foreground": "#00ffff" } },
  }`);

  assert.equal(result?.theme.colors["syntax-comment"], "#888888");
  assert.equal(result?.theme.colors["syntax-keyword"], "#ff00ff");
  assert.equal(result?.theme.colors["syntax-title"], "#00ff00");
  assert.equal(result?.theme.colors["syntax-type"], "#00ffff");
});

test("failing contrast warns but still imports", () => {
  const result = imported(`{ "type": "dark", "colors": {
    "editor.background": "#202020", "disabledForeground": "#333333" } }`);

  assert.ok(result?.warnings.some((each) => each.startsWith("text-faint on bg is")));
});

test("include and external token files are reported, never read", () => {
  const result = imported(`{ "include": "../../etc/passwd", "tokenColors": "./tokens.json",
    "colors": { "editor.background": "#000000", "editor.foreground": "#zzz" } }`);

  assert.ok(result?.warnings.some((each) => each.includes("was not read")));
  assert.ok(result?.warnings.some((each) => each.includes("not a hex colour")));
});

function reject(source: string): string {
  const result = importVsCodeTheme(source, null, CANDIDATES);

  return result.kind === "invalid" ? result.message : "accepted";
}

test("bad input is rejected with a reason", () => {
  assert.match(reject("[1, 2]"), /JSON object/);
  assert.match(reject("not json"), /Not valid JSON/);
  assert.match(reject(`{ "name": "empty" }`), /No colours/);
  assert.match(reject(`{"x":"${"a".repeat(MAX_THEME_BYTES)}"}`), /over 1 MB/);
});

test("names fall back to the file name and drop control characters", () => {
  const result = imported(
    `{ "colors": { "editor.background": "#000000" } }`,
    "My\u0007 Theme.json",
  );

  assert.equal(result?.theme.label, "My Theme");
  assert.equal(result?.fallback.scheme, DARK_THEME.scheme);
});
