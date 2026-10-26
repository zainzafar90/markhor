import { createPortal } from "react-dom";
import type { ReactElement } from "react";

import { pickVoiceRecognizer } from "../dictation/dictation-source.ts";
import { useDictationSettings } from "../dictation/use-dictation-settings.ts";
import { useChatModel } from "../models/use-chat-model.ts";
import { useShortcutBindings } from "../shortcuts/use-shortcut-bindings.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { VoiceModeBar } from "./voice-mode-bar.tsx";
import { VoiceModeButton } from "./voice-mode-button.tsx";
import { useVoiceMode } from "./use-voice-mode.ts";

/* the header button, and the panel in the slot above the composer */
export function VoiceMode(props: {
  store: TranscriptStore;
  defaultModel: string | null;
  slot: HTMLElement | null;
}): ReactElement {
  const chat = useChatModel(props.store.conversationId, props.defaultModel);
  const { voice, state, blocked } = useVoiceMode({ store: props.store, model: chat.send });
  const { bindings } = useShortcutBindings();
  const { settings } = useDictationSettings();
  const levels = pickVoiceRecognizer({ browserSpeech: settings.browserSpeech })?.levels ?? false;

  return (
    <>
      <VoiceModeButton
        voice={voice}
        phase={state.view.phase}
        blocked={blocked}
        combo={bindings.get("voice.mode") ?? null}
      />
      {props.slot &&
        createPortal(<VoiceModeBar voice={voice} state={state} levels={levels} />, props.slot)}
    </>
  );
}
