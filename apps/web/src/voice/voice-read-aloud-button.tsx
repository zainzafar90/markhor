import type { ReactElement } from "react";
import { useAppSession } from "../app/app-context.tsx";

import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { readReply, reader } from "./voice-read-aloud.ts";
import { ReadControls } from "./voice-read-controls.tsx";
import { isMine, useAbility, useReadState } from "./voice-read-state.ts";
import { PauseIcon, ResumeIcon, SpeakerIcon } from "./voice-icons.tsx";
import "../styles/message-row.css";
import "../styles/voice-read-aloud.css";

type Main = { label: string; description: string; icon: ReactElement };

function mainAction(phase: "speaking" | "paused" | null): Main {
  if (phase === "speaking") {
    return { label: "Pause", description: "Pause reading", icon: <PauseIcon /> };
  }

  if (phase === "paused") {
    return { label: "Resume", description: "Resume reading", icon: <ResumeIcon /> };
  }

  return { label: "Read aloud", description: "Read this reply aloud", icon: <SpeakerIcon /> };
}

/* "Read aloud" on a finished reply; the same button pauses and resumes */
export function ReadAloudButton(props: {
  store: TranscriptStore;
  runId: string;
}): ReactElement | null {
  const session = useAppSession();
  const ability = useAbility();
  const state = useReadState();
  const owner = { conversationId: props.store.conversationId, runId: props.runId };
  const mine = isMine(state, owner);

  if (ability.kind === "none") {
    return null;
  }

  if (ability.kind === "blocked") {
    return (
      <span className="read-aloud">
        <span className="message-row-button read-aloud-blocked" aria-disabled="true">
          <SpeakerIcon />
          {ability.message}
        </span>
      </span>
    );
  }

  const reading = mine && state.kind === "reading" ? state : null;
  const main = mainAction(reading?.phase ?? null);

  function press(): void {
    if (reading === null) {
      void readReply(props.store, props.runId, {
        getBlocks: session.api.getBlocks,
        onUnauthorized: session.reportUnauthorized,
      });
    } else if (reading.phase === "paused") {
      reader.resume();
    } else {
      reader.pause();
    }
  }

  return (
    <span className="read-aloud">
      <button
        type="button"
        className="message-row-button"
        aria-label={main.description}
        onClick={press}
      >
        {main.icon}
        {main.label}
      </button>
      {reading !== null && <ReadControls index={reading.index} total={reading.total} />}
      {mine && state.kind === "failed" && (
        <span className="read-aloud-failed" role="alert">
          {state.message}
        </span>
      )}
    </span>
  );
}
