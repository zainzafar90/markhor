import { diagramTheme, toHex, type Palette } from "./rich-diagram-theme.ts";
import type { DiagramTheme } from "./rich-diagram-protocol.ts";

export type ThemeRead = { kind: "ok"; theme: DiagramTheme } | { kind: "failed"; reason: string };

const ROLES: ReadonlyArray<readonly [keyof Palette, string]> = [
  ["bg", "--bg"],
  ["raised", "--bg-raised"],
  ["subtle", "--bg-subtle"],
  ["border", "--border-strong"],
  ["text", "--text"],
  ["muted", "--text-muted"],
  ["accent", "--accent-tint"],
  ["blue", "--tone-blue"],
  ["green", "--tone-green"],
  ["amber", "--tone-amber"],
  ["red", "--tone-red"],
];

function isPalette(found: Partial<Palette>): found is Palette {
  return ROLES.every(([role]) => found[role] !== undefined);
}

/* a probe resolves light-dark() and named themes the way the page paints them */
export function readTheme(doc: Document): ThemeRead {
  const probe = doc.createElement("span");
  const found: Partial<Palette> = {};

  probe.style.cssText = "position:absolute;visibility:hidden;pointer-events:none";
  doc.documentElement.append(probe);

  try {
    for (const [role, variable] of ROLES) {
      probe.style.color = `var(${variable})`;

      const hex = toHex(getComputedStyle(probe).color);

      if (hex === null) {
        return { kind: "failed", reason: `the theme colour ${variable} could not be read` };
      }

      found[role] = hex;
    }
  } finally {
    probe.remove();
  }

  return isPalette(found)
    ? { kind: "ok", theme: diagramTheme(found) }
    : { kind: "failed", reason: "the theme is incomplete" };
}
