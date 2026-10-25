import type { ThemeColors, ThemeRole } from "./theme-roles.ts";

export const MIN_TEXT_CONTRAST = 4.5;

/* WCAG 1.4.11: focus rings and selection marks */
export const MIN_INDICATOR_CONTRAST = 3;

export type ContrastPair = { readonly fg: ThemeRole; readonly bg: ThemeRole };

export type ContrastResult = ContrastPair & { readonly ratio: number; readonly minimum: number };

const SURFACES: readonly ThemeRole[] = [
  "bg",
  "bg-sidebar",
  "bg-raised",
  "bg-subtle",
  "bg-hover",
  "bg-active",
  "bg-user",
];
const READING: readonly ThemeRole[] = ["text", "text-muted", "text-faint", "accent-tint"];
const TONES = ["blue", "amber", "red", "green"] as const;
const SYNTAX: readonly ThemeRole[] = [
  "syntax-keyword",
  "syntax-string",
  "syntax-number",
  "syntax-comment",
  "syntax-title",
  "syntax-type",
  "syntax-attr",
];

function pairs(fgs: readonly ThemeRole[], bgs: readonly ThemeRole[]): ContrastPair[] {
  return fgs.flatMap((fg) => bgs.map((bg) => ({ fg, bg })));
}

/* the foreground/background pairs the UI actually paints */
export const TEXT_PAIRS: readonly ContrastPair[] = [
  ...pairs(READING, SURFACES),
  ...pairs(["tone-blue", "tone-amber", "tone-orange", "tone-red", "tone-green"], SURFACES),
  ...TONES.map((tone): ContrastPair => ({ fg: `tone-${tone}`, bg: `tone-${tone}-bg` })),
  ...pairs(
    ["text", "text-muted"],
    ["tone-blue-bg", "tone-amber-bg", "tone-red-bg", "tone-green-bg"],
  ),
  { fg: "accent-text", bg: "accent" },
  ...pairs([...SYNTAX, "text"], ["code-bg"]),
  ...pairs(["text", "text-muted"], ["code-inline-bg", "syntax-addition-bg", "syntax-deletion-bg"]),
];

/* focus ring and the selected-segment rule */
export const INDICATOR_PAIRS: readonly ContrastPair[] = pairs(["focus", "accent-tint"], SURFACES);

/* #rgb, #rrggbb or #rrggbbaa; alpha is ignored */
export function parseHex(color: string): [number, number, number] | null {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.exec(color.trim());

  if (!match?.[1]) {
    return null;
  }

  const hex =
    match[1].length === 3 ? [...match[1]].map((digit) => digit + digit).join("") : match[1];
  const byte = (at: number): number => Number.parseInt(hex.slice(at, at + 2), 16);

  return [byte(0), byte(2), byte(4)];
}

function channel(value: number): number {
  const scaled = value / 255;

  return scaled <= 0.03928 ? scaled / 12.92 : ((scaled + 0.055) / 1.055) ** 2.4;
}

export function luminance(rgb: readonly [number, number, number]): number {
  const [red, green, blue] = rgb.map(channel);

  return 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0);
}

/* WCAG 2 contrast ratio, 1 to 21 */
export function contrastRatio(fg: string, bg: string): number | null {
  const fore = parseHex(fg);
  const back = parseHex(bg);

  if (!fore || !back) {
    return null;
  }

  const one = luminance(fore);
  const two = luminance(back);

  return (Math.max(one, two) + 0.05) / (Math.min(one, two) + 0.05);
}

function failing(
  colors: ThemeColors,
  list: readonly ContrastPair[],
  minimum: number,
): ContrastResult[] {
  return list
    .map((pair) => ({
      ...pair,
      minimum,
      ratio: contrastRatio(colors[pair.fg], colors[pair.bg]) ?? 0,
    }))
    .filter((result) => result.ratio < minimum);
}

export function contrastFailures(colors: ThemeColors): ContrastResult[] {
  return [
    ...failing(colors, TEXT_PAIRS, MIN_TEXT_CONTRAST),
    ...failing(colors, INDICATOR_PAIRS, MIN_INDICATOR_CONTRAST),
  ];
}
