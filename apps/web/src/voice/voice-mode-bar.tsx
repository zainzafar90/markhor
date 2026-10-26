import type { ReactElement } from "react";

import { DictationStrip } from "../dictation/dictation-strip.tsx";
import { shellDictation } from "../dictation/dictation-shell.ts";
import type { TakeView } from "../dictation/dictation-take-types.ts";
import type { VoiceController, VoiceState, VoiceView } from "./voice-mode-types.ts";
import "../styles/dictation.css";
import "../styles/voice-mode.css";

/* the dictation indicator shows whenever the mic is open or opening */
function indicatorOf(view: VoiceView): TakeView {
  switch (view.phase) {
    case "starting": {
      return { phase: "starting" };
    }
    case "listening": {
      return { phase: "listening", mode: "toggle", shown: view.shown, left: null };
    }
    case "finishing": {
      return { phase: "finishing" };
    }
    default: {
      return { phase: "idle" };
    }
  }
}

function openSystemSettings(): void {
  shellDictation()
    ?.openSettings()
    .catch((error: unknown) => console.warn("zenro: cannot open System Settings", error));
}

const STATUS: Partial<Record<VoiceView["phase"], string>> = {
  preparing: "Getting the reply ready…",
  speaking: "Reading the reply. Tap anywhere to talk.",
  paused: "Paused. The microphone is off.",
};

function statusOf(view: VoiceView): string | null {
  if (view.phase === "waiting") {
    return view.queued ? "Queued behind the running turn" : "Waiting for the agent";
  }

  return STATUS[view.phase] ?? null;
}

function Words(props: { text: string; onEdit(): void }): ReactElement {
  return (
    <>
      <button
        type="button"
        className="voice-mode-words"
        data-testid="voice-mode-words"
        aria-label={`Sending: ${props.text}. Tap to edit instead`}
        onClick={props.onEdit}
      >
        {props.text}
      </button>
      <p className="voice-mode-note">Sending… tap to edit</p>
    </>
  );
}

function Buttons(props: { view: VoiceView; voice: VoiceController }): ReactElement {
  const { view, voice } = props;

  return (
    <span className="voice-mode-buttons">
      {view.phase === "listening" && (
        <button type="button" className="button" onClick={voice.finishSpeaking}>
          Done talking
        </button>
      )}
      {view.phase === "paused" && (
        <button type="button" className="button primary" onClick={voice.listenAgain}>
          Listen again
        </button>
      )}
      <button type="button" className="button" onClick={() => voice.end("user")}>
        End
      </button>
    </span>
  );
}

/* voice mode's panel above the composer: indicator, words, controls */
export function VoiceModeBar(props: {
  voice: VoiceController;
  state: VoiceState;
  levels: boolean;
}): ReactElement | null {
  const { voice, state } = props;
  const { view, notice } = state;
  const status = statusOf(view);

  if (view.phase === "off" && notice === null) {
    return null;
  }

  return (
    <section
      className="voice-mode-bar"
      aria-label="Voice mode"
      data-testid="voice-mode-bar"
      data-phase={view.phase}
    >
      <DictationStrip
        state={{ view: indicatorOf(view), notice }}
        levels={props.levels}
        onOpenSettings={openSystemSettings}
        onDismiss={voice.dismiss}
      />
      {view.phase === "confirming" && <Words text={view.text} onEdit={voice.edit} />}
      {status !== null && (
        <p className="voice-mode-note" role="status">
          {status}
        </p>
      )}
      {view.phase !== "off" && <Buttons view={view} voice={voice} />}
    </section>
  );
}
