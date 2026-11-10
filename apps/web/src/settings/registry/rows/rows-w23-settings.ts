import { settingRow } from "../settings-row-spec.ts";

export const REST_ROWS = [
  settingRow("general", "Collapse diff files", "closed folded default files", async () => {
    const { diffCollapsedFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

    return diffCollapsedFlag.set(false);
  }),
  settingRow("general", "Show skills in the slash menu", "skill dollar commands hide", async () => {
    const { slashHideSkillsFlag } = await import("../../../composer/slash/slash-skills-pref.ts");

    return slashHideSkillsFlag.set(false);
  }),
];
