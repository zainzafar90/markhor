import type { ReactElement } from "react";

import "../../styles/transcript-tail.css";
import { ActivityLine } from "../activity/activity-line.tsx";
import type { TranscriptPhase } from "../run/transcript-phase.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { WaitingRow } from "../waiting/waiting-row.tsx";

function RunWorking(props: { store: TranscriptStore; runId: string }): ReactElement {
  const timing = props.store.runClock.timing(props.runId);

  return (
    <ActivityLine store={props.store} runId={props.runId} startedAt={timing?.startedAt ?? null} />
  );
}

export function TranscriptTail(props: {
  store: TranscriptStore;
  order: readonly string[];
  phase: TranscriptPhase;
  activeRunId: string | null;
  awaiting: boolean;
  waiting: boolean;
}): ReactElement | null {
  const { store, order, phase, activeRunId } = props;

  if (props.waiting) {
    return <WaitingRow kind="waiting" />;
  }

  if (activeRunId !== null) {
    return props.awaiting ? null : <RunWorking store={store} runId={activeRunId} />;
  }

  const last = store.blocks.get(order.at(-1) ?? "");
  const settled = phase.kind === "ready" && phase.window === "latest";

  if (!settled || last?.kind !== "run_status") {
    return null;
  }

  return <div className="transcript-tail" />;
}
