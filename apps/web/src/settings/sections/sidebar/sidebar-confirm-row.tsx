import type { ReactElement } from "react";

import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";
import { archiveConfirmSetting } from "../../../sidebar/sidebar-confirm-settings.ts";

export function SidebarConfirmRow(): ReactElement {
  const asks = archiveConfirmSetting.use() === "ask";

  return (
    <SettingsRow
      title="Confirm before archiving"
      note="Off archives at once and keeps the worktree. Deleting for good always asks."
    >
      <SettingsSwitch
        label="Confirm before archiving"
        checked={asks}
        onChange={(next) => {
          if (!archiveConfirmSetting.set(next ? "ask" : "skip")) {
            console.warn("markhor: archive confirm not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
