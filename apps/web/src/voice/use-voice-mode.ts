import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { sendChatMessage } from "../composer/composer-send.ts";
import { useDictationSettings } from "../dictation/use-dictation-settings.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { useNewestAwaiting } from "../transcript/transcript-hooks.ts";
import { blockReasonNow, newVoiceMode, type LiveVoice } from "./voice-mode-deps.ts";
import type { VoiceController, VoiceState } from "./voice-mode-types.ts";
import { useVoiceGuards, useVoiceShortcut } from "./use-voice-mode-guards.ts";
import { useVoiceModeSettings } from "./use-voice-mode-settings.ts";
import { useAbility } from "./voice-read-state.ts";

export type VoiceModeView = {
  voice: VoiceController;
  state: VoiceState;
  /* why the button is off, or null */
  blocked: string | null;
};

/* one voice mode for the open chat; it ends when the chat does */
export function useVoiceMode(input: {
  store: TranscriptStore;
  model: string | null;
}): VoiceModeView {
  const session = useAppSession();
  const { connection } = useSyncSnapshot();
  const dictation = useDictationSettings().settings;
  const mode = useVoiceModeSettings().settings;
  const { store, model } = input;
  const live: LiveVoice = {
    send: (text) => sendChatMessage(session, store, text, model),
    online: connection !== "offline",
    browserSpeech: dictation.browserSpeech,
    language: dictation.language,
    silenceMs: mode.silenceMs,
    tones: mode.tones,
  };
  const [{ voice, attach }] = useState(() => newVoiceMode(store));

  useLayoutEffect(() => attach(live));

  const state = useSyncExternalStore(voice.subscribe, voice.get);
  const awaiting = useNewestAwaiting(store) !== null;

  /* re-render when a browser voice arrives */
  useAbility();
  useVoiceShortcut(voice);
  useVoiceGuards(voice, state.view.phase !== "off");
  useEffect(() => () => voice.end("left"), [voice]);

  return { voice, state, blocked: blockReasonNow(live, awaiting) };
}
