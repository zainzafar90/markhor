import type { ReactElement } from "react";

import { useFlag } from "../../../markdown/rich/rich-flag-store.ts";
import { loneHoldFlag } from "../../../preview/prefs/preview-flags.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";

export function BrowserFlagRows(): ReactElement {
  const hold = useFlag(loneHoldFlag);

  return (
    <SettingsRow
      title="Open a lone server automatically"
      note="When one dev server runs, the preview opens it without a click."
    >
      <SettingsSwitch
        label="Open a lone server automatically"
        checked={!hold}
        onChange={(next) => {
          if (!loneHoldFlag.set(!next)) {
            console.warn("markhor: preview setting not saved");
          }
        }}
      />
    </SettingsRow>
  );
}
