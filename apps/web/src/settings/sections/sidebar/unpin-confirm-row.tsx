import type { ReactElement } from "react";

import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";
import { unpinConfirmSetting } from "../../../sidebar/sidebar-confirm-settings.ts";

export function UnpinConfirmRow(): ReactElement {
  const asks = unpinConfirmSetting.use() === "ask";

  return (
    <SettingsRow
      title="Confirm before unpinning"
      note="Asks before unpinning several selected chats. Off unpins at once."
    >
      <SettingsSwitch
        label="Confirm before unpinning"
        checked={asks}
        onChange={(next) => {
          if (!unpinConfirmSetting.set(next ? "ask" : "skip")) {
            console.warn("markhor: unpin confirm not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
