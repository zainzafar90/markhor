import { contrastRatio, parseHex } from "./theme-contrast.ts";

type Rgb = readonly [number, number, number];

const HEX = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;

function byteHex(value: number): string {
  return Math.round(Math.min(255, Math.max(0, value)))
    .toString(16)
    .padStart(2, "0");
}

function toHex(rgb: Rgb): string {
  return `#${rgb.map(byteHex).join("")}`;
}

/* #rgb, #rgba, #rrggbb, #rrggbbaa to lowercase long form */
export function normalizeHex(value: string): string | null {
  const match = HEX.exec(value.trim());

  if (!match?.[1]) {
    return null;
  }

  const digits = match[1].toLowerCase();
  const long = digits.length <= 4 ? [...digits].map((digit) => digit + digit).join("") : digits;

  return long.endsWith("ff") && long.length === 8 ? `#${long.slice(0, 6)}` : `#${long}`;
}

export function alphaOf(hex: string): number {
  const long = normalizeHex(hex);

  return long && long.length === 9 ? Number.parseInt(long.slice(7), 16) / 255 : 1;
}

function rgbOf(hex: string): Rgb {
  return parseHex(normalizeHex(hex) ?? "#000000") ?? [0, 0, 0];
}

/* amount 0 keeps from, 1 gives to */
export function mixHex(from: string, to: string, amount: number): string {
  const one = rgbOf(from);
  const two = rgbOf(to);

  const blend = (left: number, right: number): number => left + (right - left) * amount;

  return toHex([blend(one[0], two[0]), blend(one[1], two[1]), blend(one[2], two[2])]);
}

export function withAlpha(hex: string, alpha: number): string {
  return `${toHex(rgbOf(hex))}${byteHex(alpha * 255)}`;
}

export function flattenOver(hex: string, background: string): string {
  return mixHex(background, toHex(rgbOf(hex)), alphaOf(hex));
}

export function minContrast(color: string, backgrounds: readonly string[]): number {
  return Math.min(...backgrounds.map((background) => contrastRatio(color, background) ?? 0));
}

/* keeps the hue, mixing toward each target in turn */
export function raiseContrast(
  color: string,
  backgrounds: readonly string[],
  minimum: number,
  prefer: readonly string[] = [],
): string {
  let best = color;
  let bestRatio = minContrast(color, backgrounds);

  if (bestRatio >= minimum) {
    return color;
  }

  for (const target of [...prefer, "#000000", "#ffffff"]) {
    for (let step = 1; step <= 100; step += 1) {
      const candidate = mixHex(color, target, step / 100);
      const ratio = minContrast(candidate, backgrounds);

      if (ratio >= minimum) {
        return candidate;
      }

      if (ratio > bestRatio) {
        best = candidate;
        bestRatio = ratio;
      }
    }
  }

  return best;
}
