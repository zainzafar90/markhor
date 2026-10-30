import { useState, type ReactElement } from "react";

import { browserMaker } from "../../dictation/dictation-browser.ts";
import { BROWSER_NOTE, BROWSER_SUMMARY } from "../../dictation/dictation-notes.ts";
import { shellDictation } from "../../dictation/dictation-shell.ts";
import type { DictationSettings } from "../../dictation/dictation-settings.ts";
import {
  changeDictationSettings,
  useDictationSettings,
} from "../../dictation/use-dictation-settings.ts";
import { isTouchOnly } from "../../file-links/touch-device.ts";
import { LearnMore } from "../page/learn-more.tsx";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { LanguageRow } from "./dictation-language-row.tsx";

/* the browser's own recogniser, on a phone or a desktop browser */
export function BrowserSpeechRow(props: {
  settings: DictationSettings;
  change(patch: Partial<DictationSettings>): void;
}): ReactElement {
  return (
    <SettingsRow
      title="Use my browser's speech recognition"
      note={<LearnMore summary={BROWSER_SUMMARY} detail={BROWSER_NOTE} />}
    >
      <SettingsSwitch
        label="Use my browser's speech recognition"
        checked={props.settings.browserSpeech}
        onChange={(browserSpeech) => props.change({ browserSpeech })}
      />
    </SettingsRow>
  );
}

function SpeechNote(props: { desktop: boolean; browser: boolean }): ReactElement | null {
  if (props.desktop) {
    return (
      <SettingsRow
        title="Speech recognition"
        note="Recognised on this Mac. Audio never leaves it."
      />
    );
  }

  if (props.browser) {
    return null;
  }

  return (
    <SettingsRow
      title="Speech recognition"
      note="Use your system dictation: Fn Fn on a Mac, or a phone's keyboard mic."
    />
  );
}

/* per device; a phone uses its keyboard mic instead */
export function DictationRows(): ReactElement | null {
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
    <SettingsGroup title="Dictation">
      <SettingsRow title="Show the mic button" note="In the composer, beside Send.">
        <SettingsSwitch
          label="Show the mic button"
          checked={settings.showMic}
          onChange={(showMic) => change({ showMic })}
        />
      </SettingsRow>
      <SpeechNote desktop={desktop} browser={browser} />
      {browser && <BrowserSpeechRow settings={settings} change={change} />}
      <LanguageRow value={settings.language} onChange={(language) => change({ language })} />
      {problems.length > 0 && (
        <SettingsProblem>
          Some dictation settings could not be read and use their defaults: {problems.join(", ")}.
        </SettingsProblem>
      )}
      {failed && (
        <SettingsProblem>This browser would not save the dictation settings.</SettingsProblem>
      )}
    </SettingsGroup>
  );
}
