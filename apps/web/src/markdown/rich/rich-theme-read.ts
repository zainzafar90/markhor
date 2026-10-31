import { diagramTheme, toHex, type Palette } from "../diagram/rich-diagram-theme.ts";
import type { DiagramTheme } from "../diagram/rich-diagram-protocol.ts";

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

/* probe resolves light-dark() like the page */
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

/* the same palette keeps its object, so nothing redraws */
export function steadyTheme(previous: ThemeRead | null, next: ThemeRead): ThemeRead {
  if (previous === null || previous.kind !== next.kind) {
    return next;
  }

  if (previous.kind === "ok" && next.kind === "ok") {
    return previous.theme.signature === next.theme.signature ? previous : next;
  }

  return previous.kind === "failed" && next.kind === "failed" && previous.reason === next.reason
    ? previous
    : next;
}
