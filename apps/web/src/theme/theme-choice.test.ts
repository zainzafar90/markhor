import assert from "node:assert/strict";
import { test } from "node:test";

import { DARK_THEME } from "./theme-builtins.ts";
import {
  applyThemeChoice,
  parseThemeChoice,
  readThemeChoice,
  serializeThemeChoice,
  writeThemeChoice,
  type ThemeChoice,
  type ThemeTarget,
} from "./theme-choice.ts";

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

test("choices survive a round trip; junk means system", () => {
  const choices: ThemeChoice[] = [
    { kind: "system" },
    { kind: "light" },
    { kind: "dark" },
    { kind: "named", name: "solarized" },
  ];

  for (const choice of choices) {
    assert.deepEqual(parseThemeChoice(serializeThemeChoice(choice)), choice);
  }

  assert.deepEqual(parseThemeChoice("named:"), { kind: "system" });
  assert.deepEqual(parseThemeChoice(null), { kind: "named", name: "markhor" });
  assert.deepEqual(parseThemeChoice("purple"), { kind: "system" });
});

test("a throwing storage reads as the default and reports a failed write", () => {
  const broken = {
    getItem: (): string | null => {
      throw new Error("denied");
    },
    setItem: (): void => {
      throw new Error("denied");
    },
  };
  const warn = console.warn;

  console.warn = () => {};

  try {
    assert.deepEqual(readThemeChoice(broken), { kind: "named", name: "markhor" });
    assert.equal(writeThemeChoice(broken, { kind: "dark" }), false);
  } finally {
    console.warn = warn;
  }
});

test("built-ins flip one attribute; named themes set every role", () => {
  const root = fakeRoot();

  assert.deepEqual(applyThemeChoice(root, { kind: "dark" }), { kind: "built-in", scheme: "dark" });
  assert.equal(root.attrs.get("data-theme"), "dark");
  assert.equal(root.props.size, 0);

  const custom = { ...DARK_THEME, name: "midnight", label: "Midnight" };
  const applied = applyThemeChoice(root, { kind: "named", name: "midnight" }, [custom]);

  assert.equal(applied.kind, "named");
  assert.equal(root.props.get("--bg"), DARK_THEME.colors.bg);

  assert.deepEqual(applyThemeChoice(root, { kind: "named", name: "gone" }, [custom]), {
    kind: "missing",
    name: "gone",
  });
  assert.equal(root.attrs.has("data-theme"), false);
  assert.equal(root.props.size, 0);
});
