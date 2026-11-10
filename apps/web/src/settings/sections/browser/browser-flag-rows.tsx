import type { ReactElement } from "react";

import { useFlag } from "../../../markdown/rich/rich-flag-store.ts";
import { linkInPaneFlag, loneHoldFlag } from "../../../preview/prefs/preview-flags.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsSwitch } from "../../page/settings-switch.tsx";

export function BrowserFlagRows(): ReactElement {
  const hold = useFlag(loneHoldFlag);
  const inPane = useFlag(linkInPaneFlag);

  return (
    <>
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
      <SettingsRow
        title="Open local links in the preview"
        note="A click on a localhost link opens the pane. Hold Ctrl or Cmd for a new tab."
      >
        <SettingsSwitch
          label="Open local links in the preview"
          checked={inPane}
          onChange={(next) => {
            if (!linkInPaneFlag.set(next)) {
              console.warn("markhor: preview setting not saved");
            }
          }}
        />
      </SettingsRow>
    </>
  );
}
