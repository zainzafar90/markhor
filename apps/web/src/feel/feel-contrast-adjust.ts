import { mixHex } from "../theme/theme-mix.ts";
import { contrastRatio, MIN_TEXT_CONTRAST, TEXT_PAIRS } from "../theme/theme-contrast.ts";
import type { ThemeColors, ThemeRole, ThemeScheme } from "../theme/theme-roles.ts";

export const MIN_CONTRAST_LEVEL = 50;
export const MAX_CONTRAST_LEVEL = 200;
export const DEFAULT_CONTRAST_LEVEL = 100;

const TEXT_ROLES: readonly ThemeRole[] = ["text", "text-muted", "text-faint"];
const BORDER_ROLES: readonly ThemeRole[] = ["border", "border-strong"];
const BACKOFF = [1, 0.75, 0.5, 0.25, 0];

export type ContrastChanges = Partial<Record<ThemeRole, string>>;

/* -0.5 at 50%, 0 at 100%, 1 at 200% */
export function contrastShift(level: number): number {
  const clamped = Math.min(MAX_CONTRAST_LEVEL, Math.max(MIN_CONTRAST_LEVEL, level));

  return (clamped - DEFAULT_CONTRAST_LEVEL) / 100;
}

function target(colors: ThemeColors, scheme: ThemeScheme, shift: number): string {
  if (shift <= 0) {
    return colors.bg;
  }

  return scheme === "dark" ? "#ffffff" : "#000000";
}

/* a text colour may never fall under the pair floor it already met */
function holdsFloor(colors: ThemeColors, role: ThemeRole, candidate: string): boolean {
  return TEXT_PAIRS.filter((pair) => pair.fg === role).every((pair) => {
    const before = contrastRatio(colors[role], colors[pair.bg]) ?? 0;
    const after = contrastRatio(candidate, colors[pair.bg]) ?? 0;

    return after >= Math.min(MIN_TEXT_CONTRAST, before);
  });
}

function shifted(
  colors: ThemeColors,
  scheme: ThemeScheme,
  role: ThemeRole,
  amount: number,
  floored: boolean,
): string {
  const aim = target(colors, scheme, amount);

  for (const step of BACKOFF) {
    const candidate = mixHex(colors[role], aim, Math.abs(amount) * step);

    if (!floored || holdsFloor(colors, role, candidate)) {
      return candidate;
    }
  }

  return colors[role];
}

/* only text and border roles move; the rest keep the theme's pairs */
export function adjustContrast(
  colors: ThemeColors,
  scheme: ThemeScheme,
  level: number,
): ContrastChanges {
  const shift = contrastShift(level);

  if (shift === 0) {
    return {};
  }

  const changes: ContrastChanges = {};

  for (const role of TEXT_ROLES) {
    changes[role] = shifted(colors, scheme, role, shift * 0.6, true);
  }

  for (const role of BORDER_ROLES) {
    changes[role] = shifted(colors, scheme, role, shift > 0 ? shift * 0.5 : shift * 0.8, false);
  }

  return changes;
}
