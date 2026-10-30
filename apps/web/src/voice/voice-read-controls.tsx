import type { ReactElement } from "react";

import { reader } from "./voice-read-aloud.ts";
import { NextIcon, StopIcon } from "./voice-icons.tsx";
import { changeSpeed, useSpeed } from "./voice-speed-store.ts";
import { nextSpeed, speedLabel } from "./voice-speed.ts";

function SpeedButton(): ReactElement {
  const { speed, problem } = useSpeed();
  const next = nextSpeed(speed);

  function change(): void {
    if (!changeSpeed(next)) {
      console.warn("markhor: read aloud speed kept for this session only");
    }

    reader.restartAtNewSpeed();
  }

  return (
    <button
      type="button"
      className="message-row-button read-aloud-speed"
      aria-label={`Reading speed ${speedLabel(speed)}. Change to ${speedLabel(next)}`}
      title={problem ? "The saved speed was unreadable; using 1×" : "Reading speed"}
      onClick={change}
    >
      {speedLabel(speed)}
    </button>
  );
}

/* next paragraph, stop and speed; pause lives on the main button */
export function ReadControls(props: { index: number; total: number }): ReactElement {
  return (
    <>
      <button
        type="button"
        className="message-row-button"
        aria-label="Next paragraph"
        title="Next paragraph"
        disabled={props.index + 1 >= props.total}
        onClick={() => reader.next()}
      >
        <NextIcon />
      </button>
      <button
        type="button"
        className="message-row-button"
        aria-label="Stop reading"
        title="Stop (Esc)"
        onClick={() => reader.stop()}
      >
        <StopIcon />
      </button>
      <SpeedButton />
      <span className="read-aloud-count" aria-hidden="true">
        {props.index + 1}/{props.total}
      </span>
    </>
  );
}
