import { useState, type ReactElement } from "react";

import { browserMaker } from "../../dictation/dictation-browser.ts";
import { shellDictation } from "../../dictation/dictation-shell.ts";
import {
  changeDictationSettings,
  useDictationSettings,
} from "../../dictation/use-dictation-settings.ts";
import { isTouchOnly } from "../../file-links/touch-device.ts";
import {
  changeVoiceModeSettings,
  useVoiceModeSettings,
} from "../../voice/use-voice-mode-settings.ts";
import { speechNote } from "../../voice/voice-speech-note.ts";
import { shellSpeech } from "../../voice/voice-synth-shell.ts";
import { SILENCE_CHOICES, type VoiceModeSettings } from "../../voice/voice-mode-settings.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../page/settings-row.tsx";
import { SettingsSelect } from "../page/settings-select.tsx";
import { SettingsSwitch } from "../page/settings-switch.tsx";
import { BrowserSpeechRow, DictationRows } from "./dictation-rows.tsx";

const PAUSES = SILENCE_CHOICES.map((ms) => ({ value: String(ms), label: `${ms / 1000} s` }));

/* phones have no recogniser, so they opt in */
function PhoneSpeechRow(): ReactElement | null {
  const { settings } = useDictationSettings();
  const [failed, setFailed] = useState(false);

  if (!isTouchOnly() || shellDictation() !== null || browserMaker() === null) {
    return null;
  }

  return (
    <>
      <BrowserSpeechRow
        settings={settings}
        change={(patch) => setFailed(!changeDictationSettings({ ...settings, ...patch }))}
      />
      {failed && <SettingsProblem>This browser would not save the setting.</SettingsProblem>}
    </>
  );
}

function VoiceModeRows(): ReactElement {
  const { settings, problems } = useVoiceModeSettings();
  const [failed, setFailed] = useState(false);

  function change(patch: Partial<VoiceModeSettings>): void {
    setFailed(!changeVoiceModeSettings({ ...settings, ...patch }));
  }

  return (
    <SettingsGroup title="Voice mode">
      <PhoneSpeechRow />
      <SettingsRow title="Read aloud" note={speechNote(shellSpeech() !== null)}>
        <span className="settings-value settings-value-plain">
          {shellSpeech() !== null ? "System voice" : "Browser voice"}
        </span>
      </SettingsRow>
      <SettingsRow
        title="Pause that ends your turn"
        note="How long you stay quiet before it sends."
      >
        <SettingsSelect
          label="Pause that ends your turn"
          choices={PAUSES}
          value={String(settings.silenceMs)}
          onChange={(ms) => change({ silenceMs: Number(ms) })}
        />
      </SettingsRow>
      <SettingsRow title="Play short tones" note="A tone when it starts and stops listening.">
        <SettingsSwitch
          label="Play short tones"
          checked={settings.tones}
          onChange={(tones) => change({ tones })}
        />
      </SettingsRow>
      {problems.length > 0 && (
        <SettingsProblem>
          Some voice mode settings could not be read and use their defaults: {problems.join(", ")}.
        </SettingsProblem>
      )}
      {failed && (
        <SettingsProblem>This browser would not save the voice mode settings.</SettingsProblem>
      )}
    </SettingsGroup>
  );
}

export function VoiceSection(): ReactElement {
  return (
    <>
      <DictationRows />
      <VoiceModeRows />
    </>
  );
}
