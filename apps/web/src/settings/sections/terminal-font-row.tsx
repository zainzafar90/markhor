import { useState, useSyncExternalStore, type ReactElement } from "react";

import { familyStore, saveFamily } from "../../terminal/terminal-font-family.ts";
import { SettingsProblem, SettingsRow } from "../page/settings-row.tsx";

/* per device: fonts are installed per machine */
export function TerminalFontRow(): ReactElement {
  const saved = useSyncExternalStore(familyStore.subscribe, familyStore.get);
  const [draft, setDraft] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  function save(): void {
    if (draft !== null) {
      setFailed(!saveFamily(draft));
    }

    setDraft(null);
  }

  return (
    <>
      <SettingsRow
        title="Terminal font"
        note="An installed font, like a Nerd Font your prompt uses. Prompt symbols fall back to a bundled font."
      >
        {draft === null ? (
          <>
            <span className="settings-unit">{saved === "" ? "IBM Plex Mono" : saved}</span>
            <button type="button" className="button small" onClick={() => setDraft(saved)}>
              Edit
            </button>
          </>
        ) : (
          <input
            className="settings-input"
            aria-label="Terminal font"
            autoFocus
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            placeholder="JetBrainsMono Nerd Font Mono"
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            onBlur={save}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                save();
              } else if (event.key === "Escape") {
                setDraft(null);
              }
            }}
          />
        )}
      </SettingsRow>
      {failed && <SettingsProblem>This browser would not save the font.</SettingsProblem>}
    </>
  );
}
