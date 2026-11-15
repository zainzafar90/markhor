import { useState, type ReactElement } from "react";

import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect } from "../../page/settings-select.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";
import { changeShelf } from "../../../sidebar/shelve/shelf-write.ts";
import {
  SHELVE_AFTER,
  keepOpenPrsSetting,
  shelveAfterSetting,
  type ShelfValue,
  type ShelveAfter,
} from "../../../sidebar/shelve/shelve-settings.ts";

const LABELS: Record<ShelveAfter, string> = {
  "1": "1 day",
  "3": "3 days",
  "7": "7 days",
  "14": "14 days",
  never: "Never",
};

function useShelfChange(): { problem: string | null; change(next: Partial<ShelfValue>): void } {
  const [problem, setProblem] = useState<string | null>(null);

  return {
    problem,
    change(next) {
      setProblem(null);
      void changeShelf(next).then(setProblem);
    },
  };
}

export function SidebarShelveRow(): ReactElement {
  const { problem, change } = useShelfChange();

  return (
    <>
      <SettingsRow
        title="Shelve chats after"
        note="Read, idle chats quiet for this long move to the Shelf."
      >
        <SettingsSelect
          label="Shelve chats after"
          value={shelveAfterSetting.use()}
          choices={SHELVE_AFTER.map((value) => ({ value, label: LABELS[value] }))}
          onChange={(after) => change({ after })}
        />
      </SettingsRow>
      {problem && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}

export function SidebarKeepPrsRow(): ReactElement {
  const { problem, change } = useShelfChange();

  return (
    <>
      <SettingsRow
        title="Keep chats with open PRs on the Deck"
        note="A chat with an open or draft pull request never shelves."
      >
        <SettingsSwitch
          label="Keep chats with open PRs on the Deck"
          checked={keepOpenPrsSetting.use() === "on"}
          onChange={(keepOpenPrs) => change({ keepOpenPrs })}
        />
      </SettingsRow>
      {problem && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}
