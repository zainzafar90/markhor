import assert from "node:assert/strict";
import { test } from "node:test";

import { loadMoreThemes, namedThemes } from "./theme-named.ts";
import { MORE_SEEDS } from "./seeds/theme-seeds-more.ts";

const CORE = 12;
const EXPECTED = [
  "vscode-dark-plus",
  "vscode-light-plus",
  "gruvbox-dark",
  "rose-pine-dawn",
  "nord",
  "one-dark-pro",
  "atom-one-dark",
  "night-owl-light",
  "winter-light",
  "palenight",
  "synthwave-84",
  "cobalt2",
  "andromeda",
  "solarized-dark",
  "monokai",
  "everforest-light",
  "kanagawa",
  "one-light",
  "catppuccin-frappe",
  "rose-pine",
  "vitesse-dark",
  "poimandres",
  "tokyo-night-storm",
  "horizon",
  "aura",
  "min-light",
  "abyss",
  "kimbie-dark",
  "quiet-light",
  "vesper",
  "github-dark-dimmed",
  "moonlight",
  "oceanic-next",
  "tomorrow-night",
  "tomorrow",
  "kanagawa-dragon",
  "nightfox",
  "oxocarbon",
  "flexoki-dark",
  "gruvbox-material",
  "jellybeans",
  "iceberg-light",
  "papercolor-light",
  "sonokai",
  "srcery",
];

test("core themes stay 12 until the extra chunk loads", () => {
  assert.equal(namedThemes().length, CORE);
});

test("no two themes share a name or label, and the expected ones exist", async () => {
  await Promise.all([loadMoreThemes(), loadMoreThemes()]);

  const all = namedThemes();
  const names = all.map((theme) => theme.name);

  assert.equal(all.length, CORE + MORE_SEEDS.length);
  assert.ok(names.length > 30);
  assert.equal(new Set(names).size, names.length);
  assert.equal(new Set(all.map((theme) => theme.label)).size, names.length);
  assert.deepEqual(
    EXPECTED.filter((name) => !names.includes(name)),
    [],
  );
  assert.equal(names[0], "markhor");
});

test("concurrent loads keep one copy of each theme", async () => {
  await Promise.all([loadMoreThemes(), loadMoreThemes()]);

  const first = namedThemes();

  await loadMoreThemes();
  assert.equal(namedThemes(), first);
  assert.equal(first.length, CORE + MORE_SEEDS.length);
});

test("each extra theme derives every colour as hex", async () => {
  await loadMoreThemes();

  for (const theme of namedThemes().slice(CORE)) {
    assert.ok(Object.values(theme.colors).every((value) => /^#[0-9a-f]{6,8}$/.test(value)));
  }
});

test("no theme carries a T3 or Zeron name", async () => {
  await loadMoreThemes();

  for (const theme of namedThemes()) {
    assert.ok(!/zeron|t3/i.test(theme.name + theme.label));
    assert.ok(!/^(grove|ocean|ember|iris)-/.test(theme.name));
  }
});
