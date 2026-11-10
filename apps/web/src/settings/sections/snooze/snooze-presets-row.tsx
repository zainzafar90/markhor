import { useState, useSyncExternalStore, type ReactElement } from "react";

import {
  DEFAULT_SNOOZE_MINUTES,
  MAX_SNOOZE_PRESETS,
  formatSnoozeInput,
  parseSnoozeInput,
  saveSnoozePresets,
  snoozePresetStore,
} from "../../../conversations/snooze/snooze-presets.ts";
import { SettingsProblem, SettingsRow } from "../../page/settings-row.tsx";

export function SnoozePresetsRow(): ReactElement {
  const saved = useSyncExternalStore(snoozePresetStore.subscribe, snoozePresetStore.get);
  const [draft, setDraft] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  function commit(): void {
    if (draft === null) {
      return;
    }

    const parsed = parseSnoozeInput(draft);

    if (parsed.kind === "invalid") {
      setProblem(parsed.message);

      return;
    }

    const stored = saveSnoozePresets(parsed.minutes.length === 0 ? null : parsed.minutes);

    setProblem(stored ? null : "This browser would not save the durations.");
    setDraft(null);
  }

  return (
    <>
      <SettingsRow
        title="Snooze durations"
        note={`Up to ${MAX_SNOOZE_PRESETS}, from 1 minute to 7 days, like 30m, 2h, 1d. Clear to restore ${formatSnoozeInput(DEFAULT_SNOOZE_MINUTES)}.`}
      >
        <input
          className="settings-input"
          aria-label="Snooze durations"
          autoComplete="off"
          spellCheck={false}
          value={draft ?? formatSnoozeInput(saved)}
          onFocus={() => setDraft(formatSnoozeInput(saved))}
          onChange={(event) => setDraft(event.target.value)}
          onBlur={commit}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              commit();
            } else if (event.key === "Escape") {
              setDraft(null);
              setProblem(null);
            }
          }}
        />
      </SettingsRow>
      {problem !== null && <SettingsProblem>{problem}</SettingsProblem>}
    </>
  );
}
