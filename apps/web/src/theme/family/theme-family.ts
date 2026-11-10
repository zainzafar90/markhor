import { parseHex } from "../theme-contrast.ts";
import type { Theme } from "../theme-roles.ts";

export const THEME_FAMILIES = [
  "Neutral",
  "Red",
  "Orange",
  "Yellow",
  "Green",
  "Teal",
  "Blue",
  "Purple",
  "Pink",
] as const;

export type ThemeFamily = (typeof THEME_FAMILIES)[number];

/* below this saturation the accent reads grey */
const NEUTRAL_SATURATION = 0.18;

const HUE_BANDS: readonly (readonly [number, ThemeFamily])[] = [
  [15, "Red"],
  [45, "Orange"],
  [70, "Yellow"],
  [165, "Green"],
  [200, "Teal"],
  [255, "Blue"],
  [295, "Purple"],
  [340, "Pink"],
];

function hueOf(
  rgb: { red: number; green: number; blue: number },
  high: number,
  delta: number,
): number {
  const { red, green, blue } = rgb;

  if (high === red) {
    return (((green - blue) / delta) * 60 + 360) % 360;
  }

  return high === green ? ((blue - red) / delta + 2) * 60 : ((red - green) / delta + 4) * 60;
}

function hslOf(hex: string): { hue: number; saturation: number } | null {
  const rgb = parseHex(hex);

  if (!rgb) {
    return null;
  }

  const [red, green, blue] = rgb.map((byte) => byte / 255) as [number, number, number];
  const high = Math.max(red, green, blue);
  const low = Math.min(red, green, blue);
  const delta = high - low;
  const lightness = (high + low) / 2;

  if (delta === 0) {
    return { hue: 0, saturation: 0 };
  }

  const saturation = delta / (1 - Math.abs(2 * lightness - 1));
  return { hue: hueOf({ red, green, blue }, high, delta), saturation };
}

export function familyOfHex(hex: string): ThemeFamily {
  const hsl = hslOf(hex);

  if (!hsl || hsl.saturation < NEUTRAL_SATURATION) {
    return "Neutral";
  }

  return HUE_BANDS.find(([limit]) => hsl.hue < limit)?.[1] ?? "Red";
}

/* family follows the accent the swatch shows */
export function themeFamily(theme: Theme): ThemeFamily {
  return familyOfHex(theme.colors["accent-tint"]);
}

export function isThemeFamily(value: string): value is ThemeFamily {
  return (THEME_FAMILIES as readonly string[]).includes(value);
}
