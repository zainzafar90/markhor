import { memo, useEffect, useState, type ReactElement } from "react";

import "../styles/transcript-tail.css";
import type { TranscriptPhase } from "./transcript-phase.ts";
import { formatElapsed } from "./transcript-run-clock.ts";
import type { TranscriptStore } from "./transcript-store.ts";

const FRAMES = [..."⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"];
const FRAME_MS = 80;

function reducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

const Spinner = memo(function Spinner(): ReactElement {
  const [frame, setFrame] = useState(0);

  useEffect(() => {
    if (reducedMotion()) {
      return;
    }

    const timer = window.setInterval(() => setFrame((at) => (at + 1) % FRAMES.length), FRAME_MS);

    return () => window.clearInterval(timer);
  }, []);

  return (
    <span className="run-spinner" aria-hidden="true">
      {FRAMES[frame]}
    </span>
  );
});

function Elapsed(props: { since: number }): ReactElement {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1_000);

    return () => window.clearInterval(timer);
  }, []);

  return (
    <span className="run-elapsed" aria-hidden="true">
      {formatElapsed(now - props.since)}
    </span>
  );
}

function RunWorking(props: { store: TranscriptStore; runId: string }): ReactElement {
  const timing = props.store.runClock.timing(props.runId);

  return (
    <div className="transcript-tail run-working" role="status">
      <Spinner />
      <span>Working</span>
      {timing && <Elapsed since={timing.startedAt} />}
    </div>
  );
}

/* parent re-renders on change, so follow stays stuck */
export function TranscriptTail(props: {
  store: TranscriptStore;
  order: readonly string[];
  phase: TranscriptPhase;
  activeRunId: string | null;
  awaiting: boolean;
}): ReactElement | null {
  const { store, order, phase, activeRunId } = props;

  if (activeRunId !== null) {
    return props.awaiting ? null : <RunWorking store={store} runId={activeRunId} />;
  }

  const last = store.blocks.get(order.at(-1) ?? "");
  const settled = phase.kind === "ready" && phase.window === "latest";

  if (!settled || last?.kind !== "run_status") {
    return null;
  }

  return (
    <div className="transcript-tail transcript-end" aria-hidden="true">
      · · ·
    </div>
  );
}
