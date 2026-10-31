import {
  contrastRatio,
  INDICATOR_PAIRS,
  MIN_INDICATOR_CONTRAST,
  MIN_TEXT_CONTRAST,
  TEXT_PAIRS,
  type ContrastPair,
} from "./theme-contrast.ts";
import { mixHex, raiseContrast, withAlpha } from "./theme-mix.ts";
import type { Theme, ThemeColors, ThemeRole, ThemeScheme } from "./theme-roles.ts";

/* a palette's own colours; the rest is derived */
export type ThemeSeed = {
  name: string;
  label: string;
  scheme: ThemeScheme;
  /* bg, sidebar, raised */
  ground: readonly [string, string, string];
  /* text, muted, faint */
  ink: readonly [string, string, string];
  accent: string;
  button?: { fill: string; text: string };
  /* blue, amber, red, green */
  tones: readonly [string, string, string, string];
  /* keyword, string, number, comment, title, type, attr */
  syntax: readonly [string, string, string, string, string, string, string];
};

function surfaces(seed: ThemeSeed, dark: boolean) {
  const [bg, sidebar, raised] = seed.ground;
  const text = seed.ink[0];
  const tint = (amount: number): string => mixHex(bg, text, amount);

  return {
    bg,
    "bg-sidebar": sidebar,
    "bg-rail": sidebar === bg ? bg : mixHex(sidebar, "#000000", dark ? 0.25 : 0.04),
    "bg-raised": raised,
    "bg-subtle": tint(dark ? 0.07 : 0.05),
    "bg-hover": tint(dark ? 0.08 : 0.06),
    "bg-active": tint(dark ? 0.13 : 0.1),
    "bg-user": tint(dark ? 0.05 : 0.045),
    border: tint(dark ? 0.1 : 0.11),
    "border-strong": tint(dark ? 0.18 : 0.22),
    "code-bg": mixHex(bg, sidebar, 0.5),
    "code-inline-bg": tint(dark ? 0.09 : 0.07),
  };
}

function tones(seed: ThemeSeed, dark: boolean) {
  const [blue, amber, red, green] = seed.tones;
  const tint = (tone: string): string => mixHex(seed.ground[0], tone, dark ? 0.16 : 0.12);

  return {
    "tone-blue": blue,
    "tone-amber": amber,
    "tone-orange": mixHex(red, amber, 0.5),
    "tone-red": red,
    "tone-green": green,
    "tone-gray": seed.ink[2],
    "tone-blue-bg": tint(blue),
    "tone-amber-bg": tint(amber),
    "tone-red-bg": tint(red),
    "tone-green-bg": tint(green),
    "syntax-addition-bg": tint(green),
    "syntax-deletion-bg": tint(red),
  };
}

function action(seed: ThemeSeed, dark: boolean) {
  const [text] = seed.ink;
  const onAccent = [seed.ground[0], "#ffffff", "#000000"].toSorted(
    (one, two) => (contrastRatio(two, seed.accent) ?? 0) - (contrastRatio(one, seed.accent) ?? 0),
  );

  return {
    accent: seed.button?.fill ?? seed.accent,
    "accent-text": seed.button?.text ?? onAccent[0] ?? text,
    "accent-tint": seed.accent,
    focus: seed.accent,
    selection: withAlpha(seed.accent, 0.3),
    "scrollbar-thumb": withAlpha(text, dark ? 0.16 : 0.2),
    backdrop: dark ? "#0000008c" : withAlpha(text, 0.32),
    shadow: dark ? "#00000080" : withAlpha(text, 0.08),
  };
}

function rawColors(seed: ThemeSeed): ThemeColors {
  const dark = seed.scheme === "dark";
  const [keyword, string, number, comment, title, type, attr] = seed.syntax;

  return {
    ...surfaces(seed, dark),
    ...tones(seed, dark),
    ...action(seed, dark),
    text: seed.ink[0],
    "text-muted": seed.ink[1],
    "text-faint": seed.ink[2],
    "syntax-keyword": keyword,
    "syntax-string": string,
    "syntax-number": number,
    "syntax-comment": comment,
    "syntax-title": title,
    "syntax-type": type,
    "syntax-attr": attr,
  };
}

function raiseAll(
  colors: Record<ThemeRole, string>,
  list: readonly ContrastPair[],
  minimum: number,
): void {
  for (const fg of new Set(list.map((pair) => pair.fg))) {
    const backgrounds = list.filter((pair) => pair.fg === fg).map((pair) => colors[pair.bg]);
    const prefer = fg.startsWith("text-") ? [colors.text] : [];

    colors[fg] = raiseContrast(colors[fg], backgrounds, minimum, prefer);
  }
}

/* raises any failing foreground; backgrounds stay as seeded */
export function hardenColors(colors: ThemeColors): ThemeColors {
  const out = { ...colors };

  raiseAll(out, TEXT_PAIRS, MIN_TEXT_CONTRAST);
  raiseAll(out, INDICATOR_PAIRS, MIN_INDICATOR_CONTRAST);
  return out;
}

export function deriveTheme(seed: ThemeSeed): Theme {
  return {
    name: seed.name,
    label: seed.label,
    scheme: seed.scheme,
    colors: hardenColors(rawColors(seed)),
  };
}
