import { useId, useState, type ReactElement } from "react";

import { browserMaker } from "../dictation/dictation-browser.ts";
import { BROWSER_NOTE } from "../dictation/dictation-settings-panel.tsx";
import { shellDictation } from "../dictation/dictation-shell.ts";
import {
  changeDictationSettings,
  useDictationSettings,
} from "../dictation/use-dictation-settings.ts";
import { isTouchOnly } from "../file-links/touch-device.ts";
import { ShortcutPicker } from "../shortcuts/shortcut-picker.tsx";
import { changeVoiceModeSettings, useVoiceModeSettings } from "./use-voice-mode-settings.ts";
import { SILENCE_CHOICES, type VoiceModeSettings } from "./voice-mode-settings.ts";

function seconds(ms: number): string {
  return `${ms / 1000} s`;
}

/* a phone has no dictation panel, so its opt-in lives here */
function PhoneOptIn(): ReactElement | null {
  const { settings } = useDictationSettings();
  const [failed, setFailed] = useState(false);

  if (!isTouchOnly() || shellDictation() !== null || browserMaker() === null) {
    return null;
  }

  return (
    <>
      <label>
        <input
          type="checkbox"
          checked={settings.browserSpeech}
          onChange={(event) =>
            setFailed(
              !changeDictationSettings({ ...settings, browserSpeech: event.target.checked }),
            )
          }
        />
        Use my browser's speech recognition
      </label>
      <p className="sidebar-note">{BROWSER_NOTE}</p>
      {failed && (
        <p className="form-error" role="alert">
          This browser would not save the setting.
        </p>
      )}
    </>
  );
}

/* per device: how long a pause ends your turn, tones, the key */
export function VoiceModeSettingsPanel(): ReactElement {
  const id = useId();
  const { settings, problems } = useVoiceModeSettings();
  const [failed, setFailed] = useState(false);

  function change(patch: Partial<VoiceModeSettings>): void {
    setFailed(!changeVoiceModeSettings({ ...settings, ...patch }));
  }

  return (
    <section className="dictation-setting" aria-labelledby={id}>
      <h3 id={id} className="sidebar-section-title">
        Voice mode
      </h3>
      <PhoneOptIn />
      <div className="dictation-language">
        <label htmlFor={`${id}-pause`}>Pause that ends your turn</label>
        <select
          id={`${id}-pause`}
          value={settings.silenceMs}
          onChange={(event) => change({ silenceMs: Number(event.target.value) })}
        >
          {SILENCE_CHOICES.map((ms) => (
            <option key={ms} value={ms}>
              {seconds(ms)}
            </option>
          ))}
        </select>
      </div>
      <label>
        <input
          type="checkbox"
          checked={settings.tones}
          onChange={(event) => change({ tones: event.target.checked })}
        />
        Play short tones
      </label>
      <ShortcutPicker id="voice.mode" />
      {problems.length > 0 && (
        <p className="form-error" role="alert">
          Some voice mode settings could not be read and use their defaults: {problems.join(", ")}.
        </p>
      )}
      {failed && (
        <p className="form-error" role="alert">
          This browser would not save the voice mode settings.
        </p>
      )}
    </section>
  );
}
