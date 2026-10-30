import { useId, useState, type ReactElement } from "react";

import { isTouchOnly } from "../file-links/touch-device.ts";
import { ShortcutPicker } from "../shortcuts/shortcut-picker.tsx";
import { browserMaker } from "./dictation-browser.ts";
import { DictationLanguage } from "./dictation-language.tsx";
import type { DictationSettings } from "./dictation-settings.ts";
import { shellDictation } from "./dictation-shell.ts";
import { pickRecognizer } from "./dictation-source.ts";
import { changeDictationSettings, useDictationSettings } from "./use-dictation-settings.ts";

export const BROWSER_NOTE =
  "Off by default. Your browser sends the audio to its own speech service (Chrome sends it to Google). Markhor never receives it.";

/* per device; a phone uses its keyboard mic instead */
export function DictationSettingsPanel(): ReactElement | null {
  const id = useId();
  const { settings, problems } = useDictationSettings();
  const [failed, setFailed] = useState(false);
  const desktop = shellDictation() !== null;
  const browser = !desktop && browserMaker() !== null;

  if (isTouchOnly()) {
    return null;
  }

  function change(patch: Partial<DictationSettings>): void {
    setFailed(!changeDictationSettings({ ...settings, ...patch }));
  }

  return (
    <section className="dictation-setting" aria-labelledby={id}>
      <h3 id={id} className="sidebar-section-title">
        Dictation
      </h3>
      <label>
        <input
          type="checkbox"
          checked={settings.showMic}
          onChange={(event) => change({ showMic: event.target.checked })}
        />
        Show the mic button
      </label>
      {desktop && (
        <p className="sidebar-note">Speech is recognised on this Mac. Audio never leaves it.</p>
      )}
      {browser && (
        <>
          <label>
            <input
              type="checkbox"
              checked={settings.browserSpeech}
              onChange={(event) => change({ browserSpeech: event.target.checked })}
            />
            Use my browser's speech recognition
          </label>
          <p className="sidebar-note">{BROWSER_NOTE}</p>
        </>
      )}
      {!desktop && !browser && (
        <p className="sidebar-note">
          Use your system dictation: Fn Fn on a Mac, or a phone's keyboard mic.
        </p>
      )}
      {pickRecognizer(settings) !== null && <ShortcutPicker id="dictation.hold" />}
      <DictationLanguage value={settings.language} onChange={(language) => change({ language })} />
      {problems.length > 0 && (
        <p className="form-error" role="alert">
          Some dictation settings could not be read and use their defaults: {problems.join(", ")}.
        </p>
      )}
      {failed && (
        <p className="form-error" role="alert">
          This browser would not save the dictation settings.
        </p>
      )}
    </section>
  );
}
