import { toHex } from "../markdown/rich-diagram-theme.ts";
import type { ShareTheme } from "./share-html-style.ts";

export type ThemeRead = { kind: "ok"; theme: ShareTheme } | { kind: "failed"; reason: string };

/* the page's variables the export reads, by role */
const ROLES: ReadonlyArray<readonly [keyof ShareTheme, string]> = [
  ["bg", "--bg"],
  ["raised", "--bg-raised"],
  ["subtle", "--bg-subtle"],
  ["border", "--border-strong"],
  ["text", "--text"],
  ["muted", "--text-muted"],
  ["accent", "--accent-tint"],
  ["warn", "--tone-amber"],
  ["code", "--code-bg"],
];

/* resolve: a variable to the colour the page shows, or null */
export function readShareTheme(resolve: (variable: string) => string | null): ThemeRead {
  const found: Partial<ShareTheme> = {};

  for (const [role, variable] of ROLES) {
    const css = resolve(variable);
    const hex = css === null ? null : toHex(css);

    if (hex === null) {
      return { kind: "failed", reason: `the theme colour ${variable} could not be read` };
    }

    found[role] = hex;
  }

  const [bg, raised, subtle, border, text, muted, accent, warn, code] = ROLES.map(
    ([role]) => found[role],
  );

  if (
    bg === undefined ||
    raised === undefined ||
    subtle === undefined ||
    border === undefined ||
    text === undefined ||
    muted === undefined ||
    accent === undefined ||
    warn === undefined ||
    code === undefined
  ) {
    return { kind: "failed", reason: "the theme is incomplete" };
  }

  return { kind: "ok", theme: { bg, raised, subtle, border, text, muted, accent, warn, code } };
}

/* a hidden probe lets the browser resolve light-dark() */
export function resolveInPage(doc: Document): (variable: string) => string | null {
  return (variable) => {
    const probe = doc.createElement("span");

    probe.style.cssText = "position:absolute;visibility:hidden;pointer-events:none";
    probe.style.color = `var(${variable})`;
    doc.documentElement.append(probe);

    try {
      return getComputedStyle(probe).color;
    } finally {
      probe.remove();
    }
  };
}
