import type { ReactElement } from "react";

import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";
import {
  SHELVE_AFTER,
  keepOpenPrsSetting,
  shelveAfterSetting,
  type ShelveAfter,
} from "../../../sidebar/shelve/shelve-settings.ts";

const LABELS: Record<ShelveAfter, string> = {
  "1": "1 day",
  "3": "3 days",
  "7": "7 days",
  "14": "14 days",
  never: "Never",
};

export function SidebarShelveRow(): ReactElement {
  return (
    <SettingsRow
      title="Shelve chats after"
      note="Read, idle chats quiet for this long move to the Shelf."
    >
      <SettingsSelect
        label="Shelve chats after"
        value={shelveAfterSetting.use()}
        choices={SHELVE_AFTER.map((value) => ({ value, label: LABELS[value] }))}
        onChange={(next) => {
          if (!shelveAfterSetting.set(next)) {
            console.warn("markhor: shelve time not saved");
          }
        }}
      />
    </SettingsRow>
  );
}

export function SidebarKeepPrsRow(): ReactElement {
  return (
    <SettingsRow
      title="Keep chats with open PRs on the Deck"
      note="A chat with an open or draft pull request never shelves."
    >
      <SettingsSwitch
        label="Keep chats with open PRs on the Deck"
        checked={keepOpenPrsSetting.use() === "on"}
        onChange={(next) => {
          if (!keepOpenPrsSetting.set(next ? "on" : "off")) {
            console.warn("markhor: open PR keep not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
