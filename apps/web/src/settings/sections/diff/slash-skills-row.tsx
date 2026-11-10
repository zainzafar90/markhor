import type { ReactElement } from "react";

import { slashHideSkillsFlag } from "../../../composer/slash/slash-skills-pref.ts";
import { useFlag } from "../../../markdown/rich/rich-flag-store.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";

export function SlashSkillsRow(): ReactElement {
  const shown = !useFlag(slashHideSkillsFlag);

  return (
    <SettingsRow title="Show skills in the slash menu" note="Off lists commands only.">
      <SettingsSwitch
        label="Show skills in the slash menu"
        checked={shown}
        onChange={(next) => {
          if (!slashHideSkillsFlag.set(!next)) {
            console.warn("markhor: slash skills not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
