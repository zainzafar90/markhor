import type { Theme } from "../theme-roles.ts";
import { groupByFamily } from "./theme-family-groups.ts";
import { themeFamily } from "./theme-family.ts";

export type ThemeSection = {
  title: string;
  rows: { theme: Theme; hint?: string }[];
};

/* current first; lone families share one section */
export function themeSections(themes: readonly Theme[], chosen: string | null): ThemeSection[] {
  const current = themes.find((theme) => theme.name === chosen);
  const rest = themes.filter((theme) => theme !== current);
  const groups = groupByFamily(rest);
  const sections: ThemeSection[] = current
    ? [{ title: "Current", rows: [{ theme: current }] }]
    : [];
  const lone = groups.filter((group) => group.themes.length === 1);

  for (const group of groups.filter((entry) => entry.themes.length > 1)) {
    sections.push({ title: group.family, rows: group.themes.map((theme) => ({ theme })) });
  }

  if (lone.length > 0) {
    sections.push({
      title: "Other",
      rows: lone.map((group) => ({
        theme: group.themes[0]!,
        hint: themeFamily(group.themes[0]!),
      })),
    });
  }

  return sections;
}
