import { PROJECT_COLORS } from "../../apps/web/src/deck/card/deck-project-colors.ts";
import { BUILT_IN_THEMES } from "../../apps/web/src/theme/theme-builtins.ts";
import { namedThemes } from "../../apps/web/src/theme/theme-named.ts";
import type { Theme, ThemeRole } from "../../apps/web/src/theme/theme-roles.ts";
import { readFileSync } from "node:fs";

/* [mobile role, web role] in output order */
const ROLE_MAP: readonly (readonly [string, ThemeRole])[] = [
  ["ground", "bg-sidebar"],
  ["panel", "bg"],
  ["card", "bg-raised"],
  ["raised", "bg-subtle"],
  ["line", "border"],
  ["strongLine", "border-strong"],
  ["text", "text"],
  ["muted", "text-muted"],
  ["faint", "text-faint"],
  ["accent", "accent-tint"],
  ["working", "tone-blue"],
  ["needsYou", "tone-amber"],
  ["done", "tone-green"],
  ["failed", "tone-red"],
];

const RADIUS_KEYS = ["card", "chip", "button", "panel", "composer"] as const;

export type Palette = { readonly name: string; readonly roles: readonly (readonly [string, string])[] };

type RadiusSet = { readonly name: string; readonly values: readonly (readonly [string, number])[] };

export type TokenModel = {
  readonly palettes: readonly Palette[];
  readonly radii: readonly RadiusSet[];
  readonly projectColors: readonly string[];
};

const PALETTE_SOURCES: readonly (readonly [string, string])[] = [
  ["night", "dark"],
  ["dusk", "dusk"],
  ["paper", "light"],
  ["mocha", "catppuccin-mocha"],
  ["latte", "catppuccin-latte"],
  ["tokyoNight", "tokyo-night"],
  ["tokyoDay", "tokyo-night-light"],
  ["dracula", "dracula"],
  ["githubDark", "github-dark"],
  ["githubLight", "github-light"],
];

function findTheme(webName: string): Theme {
  const theme = [...BUILT_IN_THEMES, ...namedThemes()].find((item) => item.name === webName);

  if (theme === undefined) {
    throw new Error(`theme not found: ${webName}`);
  }

  return theme;
}

function toPalette([name, webName]: readonly [string, string]): Palette {
  const theme = findTheme(webName);

  return { name, roles: ROLE_MAP.map(([role, source]) => [role, theme.colors[source]]) };
}

function readRadiusBlocks(css: string): Map<string, Map<string, number>> {
  const blocks = new Map<string, Map<string, number>>();

  for (const match of css.matchAll(/:root(?:\[data-roundness="(\w+)"\])?\s*\{([^}]*)\}/g)) {
    const body = match[2] ?? "";

    if (!body.includes("--radius-card")) {
      continue;
    }

    const values = new Map<string, number>();

    for (const decl of body.matchAll(/--radius-(\w+):\s*(\d+)px/g)) {
      values.set(decl[1] ?? "", Number(decl[2]));
    }

    blocks.set(match[1] ?? "soft", values);
  }

  return blocks;
}

function toRadiusSet(name: string, blocks: Map<string, Map<string, number>>): RadiusSet {
  const block = blocks.get(name);

  if (block === undefined) {
    throw new Error(`roundness block missing: ${name}`);
  }

  return {
    name,
    values: RADIUS_KEYS.map((key) => {
      const value = block.get(key);

      if (value === undefined) {
        throw new Error(`radius missing: ${name}.${key}`);
      }

      return [key, value] as const;
    }),
  };
}

export function buildModel(): TokenModel {
  const css = readFileSync(new URL("../../apps/web/src/styles/tokens.css", import.meta.url), "utf8");
  const blocks = readRadiusBlocks(css);

  return {
    palettes: PALETTE_SOURCES.map(toPalette),
    radii: ["sharp", "soft", "round"].map((name) => toRadiusSet(name, blocks)),
    projectColors: PROJECT_COLORS,
  };
}
