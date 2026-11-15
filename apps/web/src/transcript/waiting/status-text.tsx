import { useEffect, useState, type ReactElement } from "react";

import { useReducedMotion } from "../../ui/use-reduced-motion.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import {
  createThoughtTracker,
  statusSeconds,
  type Newest,
  type ThoughtTracker,
} from "./status-thought.ts";
import { newestTurnBlock } from "./newest-turn-block.ts";
import { statusWord } from "./status-word.ts";
import { compactingLine } from "./compacting-state.ts";

function newestOf(store: TranscriptStore): Newest {
  const block = newestTurnBlock(store.blocks);

  if (!block) {
    return null;
  }

  return {
    id: block.block_id,
    kind: block.kind,
    length: block.kind === "reasoning" ? block.text.length : 0,
  };
}

function useNow(store: TranscriptStore, tracker: ThoughtTracker): number {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const tick = (): void => {
      const at = Date.now();

      tracker.observe(newestOf(store), at);
      setNow(at);
    };
    const timer = window.setInterval(tick, 1_000);
    const stop = store.blocks.subscribeAny(tick);

    tick();

    return () => {
      window.clearInterval(timer);
      stop();
    };
  }, [store, tracker]);

  return now;
}

/* thought newest: seconds text; else word */
export function StatusText(props: {
  store: TranscriptStore;
  turnId: string;
  startedAt: number | null;
}): ReactElement {
  const { store } = props;
  const reduced = useReducedMotion();
  const [mounted] = useState(() => Date.now());
  const [tracker] = useState(createThoughtTracker);
  const now = useNow(store, tracker);

  const compacting = store.runClock.compacting();

  if (compacting !== null) {
    return (
      <span className="status-text status-muted">{compactingLine(now - compacting.since)}</span>
    );
  }

  const since = props.startedAt ?? mounted;
  const form = tracker.form(now);
  const seconds = statusSeconds(form, now - since, tracker.thoughtMs());

  if (seconds !== null) {
    return <span className="status-text status-muted">{seconds}</span>;
  }

  const word = statusWord(props.turnId, now - since, reduced);

  return (
    <span className="status-text status-word" key={word}>
      {word}
    </span>
  );
}
