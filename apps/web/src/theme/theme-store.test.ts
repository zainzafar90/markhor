import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { DARK_THEME } from "./theme-builtins.ts";
import { readThemeChoice, type ThemeTarget } from "./theme-choice.ts";
import { CUSTOM_THEMES_KEY, MAX_CUSTOM_THEMES, parseCustomThemes } from "./theme-custom.ts";
import { loadMoreThemes, namedThemes } from "./theme-named.ts";
import { createThemeStore } from "./theme-store.ts";

/* quota: the longest value it will store */
function memory(quota = Number.POSITIVE_INFINITY) {
  const items = new Map<string, string>();

  return {
    items,
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => {
      if (value.length > quota) {
        throw new Error("quota");
      }

      items.set(key, value);
    },
  };
}

function fakeRoot(): ThemeTarget & { attrs: Map<string, string>; props: Map<string, string> } {
  const attrs = new Map<string, string>();
  const props = new Map<string, string>();

  return {
    attrs,
    props,
    setAttribute: (name, value) => void attrs.set(name, value),
    removeAttribute: (name) => void attrs.delete(name),
    style: {
      setProperty: (name, value) => void props.set(name, value ?? ""),
      removeProperty: (name) => {
        props.delete(name);
        return "";
      },
    },
  };
}

const quiet = <T>(run: () => T): T => {
  const warn = console.warn;

  console.warn = () => {};

  try {
    return run();
  } finally {
    console.warn = warn;
  }
};

const custom = (name: string) => ({ ...DARK_THEME, name, label: name });

test("a refused write keeps the choice for the page and says so", () => {
  const store = createThemeStore({ storage: memory(0), root: fakeRoot() });

  quiet(() => store.choose({ kind: "dark" }));

  assert.deepEqual(store.state().choice, { kind: "dark" });
  assert.equal(store.state().unsaved, true);
});

test("preview never saves; ending it restores the choice", () => {
  const storage = memory();
  const root = fakeRoot();
  const store = createThemeStore({ storage, root });

  store.choose({ kind: "light" });
  store.preview({ kind: "named", name: "dracula" });
  assert.equal(root.attrs.get("data-theme"), "dark");
  assert.deepEqual(readThemeChoice(storage), { kind: "light" });

  store.endPreview();
  assert.equal(root.attrs.get("data-theme"), "light");
  assert.equal(root.props.size, 0);
});

test("custom themes are bounded; deleting the chosen one falls back to system", () => {
  const storage = memory();
  const store = createThemeStore({ storage, root: fakeRoot() });

  for (let index = 0; index < MAX_CUSTOM_THEMES; index += 1) {
    assert.equal(store.addCustom(custom(`custom-t${index}`)).kind, "saved");
  }

  assert.equal(store.addCustom(custom("custom-extra")).kind, "full");
  assert.equal(store.addCustom(custom("custom-t3")).kind, "saved");

  store.choose({ kind: "named", name: "custom-t3" });
  assert.ok(store.removeCustom("custom-t3"));
  assert.deepEqual(store.state().choice, { kind: "system" });
  assert.equal(parseCustomThemes(storage.items.get(CUSTOM_THEMES_KEY) ?? null).length, 23);
});

test("stored custom themes are untrusted: bad roles are dropped", () => {
  const bad = { ...custom("custom-bad"), colors: { ...DARK_THEME.colors, bg: "red;}" } };
  const raw = JSON.stringify([custom("custom-ok"), bad, { name: "x" }]);

  assert.deepEqual(
    quiet(() => parseCustomThemes(raw)).map((theme) => theme.name),
    ["custom-ok"],
  );
  assert.deepEqual(
    quiet(() => parseCustomThemes("{")),
    [],
  );
});

const BOOT = /<script id="theme-boot">([\s\S]*?)<\/script>/.exec(
  readFileSync(join(import.meta.dirname, "../../index.html"), "utf8"),
)?.[1];

function boot(storage: ReturnType<typeof memory>) {
  const root = fakeRoot();

  new Function("localStorage", "document", BOOT ?? "")(storage, { documentElement: root });
  return root;
}

test("index.html boot script applies what the store cached", () => {
  const storage = memory();
  const store = createThemeStore({ storage, root: fakeRoot() });

  store.choose({ kind: "named", name: "tokyo-night" });

  const root = boot(storage);

  assert.equal(root.attrs.get("data-theme"), "dark");
  assert.equal(root.props.get("--bg"), "#1a1b26");

  store.choose({ kind: "dark" });
  assert.equal(boot(storage).props.size, 0);
  assert.equal(boot(storage).attrs.get("data-theme"), "dark");
});

test("a write refused near quota keeps the old record whole and says unsaved", () => {
  const storage = memory(200);
  const store = createThemeStore({ storage, root: fakeRoot() });

  store.choose({ kind: "dark" });
  quiet(() => store.choose({ kind: "named", name: "tokyo-night" }));

  assert.equal(store.state().unsaved, true);
  assert.deepEqual(readThemeChoice(storage), { kind: "dark" });
  assert.equal(boot(storage).attrs.get("data-theme"), "dark");
  assert.equal(boot(storage).props.size, 0);
});

test("choices saved before the single record still boot and read", () => {
  const storage = memory();
  const vars = { name: "tokyo-night", scheme: "dark", colors: { bg: "#1a1b26" } };

  storage.items.set("markhor.theme", "named:tokyo-night");
  storage.items.set("markhor.theme-vars", JSON.stringify(vars));
  assert.equal(boot(storage).props.get("--bg"), "#1a1b26");
  assert.deepEqual(readThemeChoice(storage), { kind: "named", name: "tokyo-night" });

  storage.items.set("markhor.theme", "light");
  assert.equal(boot(storage).attrs.get("data-theme"), "light");

  storage.items.set("markhor.theme", "{broken");
  assert.equal(quiet(() => boot(storage)).props.get("--accent-tint"), "#5ce0c0");
  assert.deepEqual(
    quiet(() => readThemeChoice(storage)),
    { kind: "named", name: "markhor" },
  );
});

test("a fresh device boots Markhor, and a saved system choice stays system", () => {
  const storage = memory();
  const fresh = boot(storage);
  const colors = Object.entries(namedThemes()[0]?.colors ?? {});

  assert.equal(fresh.attrs.get("data-theme"), "dark");
  assert.deepEqual(
    [...fresh.props],
    colors.map(([role, hex]) => [`--${role}`, hex]),
  );
  assert.deepEqual(readThemeChoice(storage), { kind: "named", name: "markhor" });

  createThemeStore({ storage, root: fakeRoot() }).choose({ kind: "system" });
  assert.equal(boot(storage).attrs.size, 0);
  assert.deepEqual(readThemeChoice(storage), { kind: "system" });
});

test("an old light or dark choice boots even when the stale colour cache is broken", () => {
  const storage = memory();

  storage.items.set("markhor.theme", "dark");
  storage.items.set("markhor.theme-vars", "{broken");
  assert.equal(quiet(() => boot(storage)).attrs.get("data-theme"), "dark");
});

test("a saved custom theme with bad colours falls back to the default theme", async () => {
  const storage = memory();
  const bad = [{ ...DARK_THEME, name: "custom-bad", label: "Bad", colors: { bg: "url(x)" } }];

  storage.setItem(CUSTOM_THEMES_KEY, JSON.stringify(bad));
  storage.setItem("markhor.theme", JSON.stringify({ choice: "named:custom-bad", vars: null }));

  const root = fakeRoot();
  const store = createThemeStore({ storage, root });

  store.applySaved();
  await loadMoreThemes();
  await new Promise((done) => setTimeout(done, 0));
  assert.deepEqual(store.state().choice, { kind: "named", name: "markhor" });
  assert.ok(root.attrs.has("data-theme"));
  assert.equal(store.state().custom.length, 0);
});
