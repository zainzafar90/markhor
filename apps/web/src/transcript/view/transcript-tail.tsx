import type { ReactElement, ReactNode } from "react";

import "../../styles/transcript-tail.css";
import { ActivityLine } from "../activity/activity-line.tsx";
import type { TranscriptPhase } from "../run/transcript-phase.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

function RunWorking(props: {
  store: TranscriptStore;
  runId: string | null;
  joined: ReactNode;
}): ReactElement {
  const { store, runId } = props;
  const timing = runId === null ? null : store.runClock.timing(runId);
  const prompt = store.blocks.newestPrompt();
  const turnId = prompt?.command_id ?? prompt?.block_id ?? runId ?? "";

  return (
    <ActivityLine
      store={store}
      runId={runId}
      turnId={turnId}
      startedAt={timing?.startedAt ?? null}
      joined={props.joined}
    />
  );
}

export function TranscriptTail(props: {
  store: TranscriptStore;
  order: readonly string[];
  phase: TranscriptPhase;
  activeRunId: string | null;
  awaiting: boolean;
  working: boolean;
  /* the queued line owns the bottom */
  queued: boolean;
  /* background tasks join the line */
  tail: ReactNode;
}): ReactElement | null {
  const { store, order, phase, activeRunId, tail } = props;

  if (props.queued) {
    return null;
  }

  if (props.working || activeRunId !== null) {
    return props.awaiting ? (
      <>{tail}</>
    ) : (
      <RunWorking store={store} runId={activeRunId} joined={tail} />
    );
  }

  const last = store.blocks.get(order.at(-1) ?? "");
  const settled = phase.kind === "ready" && phase.window === "latest";

  if (!settled || last?.kind !== "run_status") {
    return <>{tail}</>;
  }

  return (
    <>
      <div className="transcript-tail" />
      {tail}
    </>
  );
}
