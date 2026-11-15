import type { ReactElement } from "react";

import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";
import {
  SETTLE_DAYS,
  settleDaysSetting,
  type SettleDays,
} from "../../../sidebar/settle/sidebar-settle-settings.ts";

const LABELS: Record<SettleDays, string> = {
  "1": "1 day",
  "3": "3 days",
  "7": "7 days",
  "14": "14 days",
};

export function SidebarSettleRow(): ReactElement {
  return (
    <SettingsRow
      title="Settle idle chats after"
      note="Read, idle chats with no activity for this long move under Settled."
    >
      <SettingsSelect
        label="Settle idle chats after"
        value={settleDaysSetting.use()}
        choices={SETTLE_DAYS.map((value) => ({ value, label: LABELS[value] }))}
        onChange={(next) => {
          if (!settleDaysSetting.set(next)) {
            console.warn("markhor: settle days not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
