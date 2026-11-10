import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "../theme-builtins.ts";
import { createThemeStore } from "../theme-store.ts";
import {
  PUBLISHED_THEME_NAME,
  publishedBody,
  readPublishedTheme,
} from "./published-theme-contract.ts";
import { shareableTheme } from "./published-theme-pick.ts";

const ENV = "0197a3c2-6b1e-7c4d-8a11-0123456789ab";
const mine = { ...DARK_THEME, name: "custom-mine", label: "Mine" };

function memory() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
  };
}

test("the server theme is read as a theme under the reserved name", () => {
  const reply = readPublishedTheme({ environment_id: ENV, theme: publishedBody(mine) });

  assert.equal(reply.theme?.name, PUBLISHED_THEME_NAME);
  assert.equal(reply.theme?.label, "Mine");
  assert.deepEqual(readPublishedTheme({ environment_id: ENV, theme: null }).theme, null);
});

test("a server theme with a bad colour or missing role is a contract failure", () => {
  const bad = { ...publishedBody(mine), colors: { ...mine.colors, bg: "red" } };
  const { bg: _bg, ...short } = mine.colors;

  assert.throws(() => readPublishedTheme({ environment_id: ENV, theme: bad }));
  assert.throws(() =>
    readPublishedTheme({ environment_id: ENV, theme: { ...publishedBody(mine), colors: short } }),
  );
  assert.throws(() => readPublishedTheme({ environment_id: ENV, theme: "x" }));
});

test("only the chosen local custom theme can be shared", () => {
  assert.equal(shareableTheme("custom-mine", [mine]), mine);
  assert.equal(shareableTheme("dracula", [mine]), null);
  assert.equal(shareableTheme(null, [mine]), null);
});

test("a shared theme joins the list; unsharing a chosen one falls back to system", () => {
  const store = createThemeStore({ storage: memory(), root: null });
  const shared = { ...mine, name: PUBLISHED_THEME_NAME };

  store.setPublished(shared);
  assert.equal(
    store.themes().some((theme) => theme.name === PUBLISHED_THEME_NAME),
    true,
  );

  store.choose({ kind: "named", name: PUBLISHED_THEME_NAME });
  store.setPublished(null);

  assert.deepEqual(store.state().choice, { kind: "system" });
  assert.equal(
    store.themes().some((theme) => theme.name === PUBLISHED_THEME_NAME),
    false,
  );
});
