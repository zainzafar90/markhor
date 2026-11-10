import { useState, type ReactElement } from "react";

import {
  checkHome,
  homeText,
  saveHome,
  useHome,
} from "../../../preview/prefs/preview-home-store.ts";
import { deviceStorage } from "../../device-storage.ts";
import { SettingsRow } from "../../page/settings-row.tsx";
import { SettingsTextField } from "../../page/settings-text-field.tsx";

const NOTE = "A local server to open when the preview starts. Leave empty for none.";

export function BrowserHomeRow(): ReactElement {
  const home = useHome();
  const [problem, setProblem] = useState<string | null>(null);

  function commit(text: string): void {
    const check = checkHome(text);

    if (check.kind === "invalid") {
      setProblem(check.reason);

      return;
    }

    setProblem(null);

    if (!saveHome(deviceStorage(), check.kind === "ok" ? check.stop : null)) {
      setProblem("This device would not save it.");
    }
  }

  return (
    <SettingsRow title="Preview home address" note={problem ?? NOTE}>
      <SettingsTextField
        label="Preview home address"
        value={home === null ? "" : homeText(home)}
        placeholder="localhost:3000"
        mono
        onCommit={commit}
      />
    </SettingsRow>
  );
}
