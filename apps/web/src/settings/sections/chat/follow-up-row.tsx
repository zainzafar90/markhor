import type { ReactElement } from "react";

import { deviceStorage } from "../../device-storage.ts";
import { saveSteerMode, useSteerMode } from "../../../steer/steer-mode.ts";
import type { SteerMode } from "../../../steer/steer-gate.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSelect, type SelectChoice } from "../../page/settings-select.tsx";

const CHOICES: readonly SelectChoice<SteerMode>[] = [
  { value: "queue", label: "Queue" },
  { value: "steer", label: "Steer" },
];

export function FollowUpRow(): ReactElement {
  const mode = useSteerMode();

  return (
    <SettingsRow
      title="Follow-up behaviour"
      note="Queue sends it after the run. Steer sends it into the run."
    >
      <SettingsSelect
        label="Follow-up behaviour"
        choices={CHOICES}
        value={mode}
        onChange={(next) => {
          if (!saveSteerMode(deviceStorage(), next)) {
            console.warn("markhor: follow-up behaviour not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
