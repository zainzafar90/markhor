import { useEffect, useState, type ReactElement } from "react";

import "../../styles/transcript-tail.css";
import "../../styles/waiting-row.css";
import { useReducedMotion } from "../../ui/use-reduced-motion.ts";
import type { WaitingKind } from "./waiting-phase.ts";
import { waitingWord, WORD_MS } from "./waiting-word.ts";

function useWord(reduced: boolean): string {
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    if (reduced) {
      return;
    }

    const started = Date.now();
    const timer = window.setInterval(() => setElapsed(Date.now() - started), WORD_MS);

    return () => window.clearInterval(timer);
  }, [reduced]);

  return waitingWord(elapsed, reduced);
}

/* same box as the activity line, so handover never moves */
export function WaitingRow(props: { kind: Exclude<WaitingKind, "none"> }): ReactElement {
  const word = useWord(useReducedMotion());
  const queued = props.kind === "queued";

  return (
    <div className="transcript-tail waiting-row" role="status" data-kind={props.kind}>
      <span className="waiting-slot" aria-hidden="true">
        <span className="waiting-spinner" />
      </span>
      <span className="waiting-word" key={queued ? "queued" : word} aria-hidden="true">
        {queued ? "Queued" : word}
      </span>
      <span className="visually-hidden">{queued ? "Queued" : "Waiting for the agent"}</span>
    </div>
  );
}
