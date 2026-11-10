import { settingRow } from "../settings-row-spec.ts";

export const DIFF_ROWS = [
  settingRow("general", "Side by side diffs", "split unified layout", async () => {
    const { diffSplitFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

    return diffSplitFlag.set(false);
  }),
  settingRow("general", "Wrap long diff lines", "wrap overflow scroll", async () => {
    const { diffWrapFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

    return diffWrapFlag.set(false);
  }),
  settingRow("general", "Ignore whitespace in diffs", "spaces indent blank", async () => {
    const { diffIgnoreSpaceFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

    return diffIgnoreSpaceFlag.set(false);
  }),
  settingRow("general", "Hide test files in diffs", "spec tests noise", async () => {
    const { diffHideTestsFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

    return diffHideTestsFlag.set(false);
  }),
  settingRow(
    "general",
    "Blue and orange diff colors",
    "color blind red green accessible",
    async () => {
      const { diffAltColorsFlag } = await import("../../../git/diff-view/diff-view-prefs.ts");

      return diffAltColorsFlag.set(false);
    },
  ),
  settingRow("general", "Wrap long code lines", "code blocks replies overflow", async () => {
    const { codeWrapFlag } = await import("../../../markdown/rich/rich-flag-store.ts");

    return codeWrapFlag.set(false);
  }),
];
