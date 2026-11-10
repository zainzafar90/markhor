import assert from "node:assert/strict";
import { test } from "node:test";

import { BUILT_IN_THEMES } from "../theme-builtins.ts";
import { mapThemes } from "./openvsx-install.ts";
import { themesFromFiles } from "./openvsx-vsix.ts";

const manifest = (themes: unknown[]) => JSON.stringify({ contributes: { themes } });

function files(entries: Record<string, string>): Map<string, string> {
  return new Map(Object.entries(entries));
}

test("themes are read with comments and trailing commas", () => {
  const found = themesFromFiles(
    files({
      "extension/package.json": manifest([
        { label: "Night", uiTheme: "vs-dark", path: "./themes/night.json" },
      ]),
      "extension/themes/night.json": `{
        // a comment
        "colors": { "editor.background": "#101010", /* x */ },
      }`,
    }),
  );

  assert.equal(found.length, 1);
  assert.equal(found[0]?.label, "Night");
  assert.equal(JSON.parse(found[0]?.source ?? "{}").type, "dark");
});

test("an include is merged under the including theme", () => {
  const [theme] = themesFromFiles(
    files({
      "extension/package.json": manifest([{ label: "A", uiTheme: "vs", path: "a.json" }]),
      "extension/a.json":
        '{ "include": "./base.json", "colors": { "editor.foreground": "#222222" } }',
      "extension/base.json":
        '{ "colors": { "editor.background": "#fafafa", "editor.foreground": "#000000" } }',
    }),
  );
  const colors = JSON.parse(theme?.source ?? "{}").colors;

  assert.equal(colors["editor.background"], "#fafafa");
  assert.equal(colors["editor.foreground"], "#222222");
});

test("an include cycle skips that theme and none readable is an error", () => {
  assert.throws(
    () =>
      themesFromFiles(
        files({
          "extension/package.json": manifest([{ label: "A", path: "a.json" }]),
          "extension/a.json": '{ "include": "./b.json" }',
          "extension/b.json": '{ "include": "./a.json" }',
        }),
      ),
    /could be read/,
  );
});

test("an include or theme path outside extension/ is skipped", () => {
  assert.throws(
    () =>
      themesFromFiles(
        files({
          "extension/package.json": manifest([{ label: "A", path: "../outside.json" }]),
        }),
      ),
    /could be read/,
  );
});

test("a package with no themes is refused", () => {
  assert.throws(
    () => themesFromFiles(files({ "extension/package.json": "{}" })),
    /no colour themes/,
  );
});

test("a package with too many themes is refused", () => {
  const many = Array.from({ length: 41 }, () => ({ label: "x", path: "a.json" }));

  assert.throws(
    () => themesFromFiles(files({ "extension/package.json": manifest(many) })),
    /too many themes/,
  );
});

test("colours map through the shared importer; bad values never become roles", () => {
  const [found] = mapThemes(
    files({
      "extension/package.json": manifest([{ label: "Mix", uiTheme: "vs-dark", path: "m.json" }]),
      "extension/m.json":
        '{ "colors": { "editor.background": "#101820", "editor.foreground": "url(x)", "sideBar.background": "javascript:1" } }',
    }),
    BUILT_IN_THEMES,
  );

  assert.equal(found?.result.kind, "ok");

  if (found?.result.kind === "ok") {
    assert.equal(found.result.theme.colors.bg, "#101820");
    assert.equal(
      found.result.warnings.some((each) => /not a hex colour/.test(each)),
      true,
    );

    for (const value of Object.values(found.result.theme.colors)) {
      assert.match(value, /^#[0-9a-f]{6}([0-9a-f]{2})?$/i);
    }
  }
});
