import type { ReactElement } from "react";

import { workingShelfSetting } from "../../../sidebar/shelf/working-shelf.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";

export function WorkingShelfRow(): ReactElement {
  return (
    <SettingsRow
      title="Working shelf"
      note="Shows chats that are running in one list under pinned. Not used with By status."
    >
      <SettingsSwitch
        label="Working shelf"
        checked={workingShelfSetting.use() === "on"}
        onChange={(next) => {
          if (!workingShelfSetting.set(next ? "on" : "off")) {
            console.warn("markhor: working shelf not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
