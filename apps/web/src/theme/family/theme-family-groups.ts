import type { Theme } from "../theme-roles.ts";
import { THEME_FAMILIES, themeFamily, type ThemeFamily } from "./theme-family.ts";

export type FamilyGroup = { family: ThemeFamily; themes: Theme[] };

/* family order fixed; list order kept inside */
export function groupByFamily(themes: readonly Theme[]): FamilyGroup[] {
  return THEME_FAMILIES.map((family) => ({
    family,
    themes: themes.filter((theme) => themeFamily(theme) === family),
  })).filter((group) => group.themes.length > 0);
}
