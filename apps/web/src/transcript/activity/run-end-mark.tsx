import type { ReactElement } from "react";

import { AgentMark } from "../../art/agent-mark.tsx";
import type { TranscriptStore } from "../store/transcript-store.ts";

export function RunEndMark(props: {
  store: TranscriptStore;
  runId: string | null;
}): ReactElement | null {
  const { store, runId } = props;
  const reaction = runId === null ? null : store.runClock.reaction(runId);

  if (runId === null || reaction === null) {
    return null;
  }

  return <AgentMark trailing state={reaction} onDone={() => store.runClock.reacted(runId)} />;
}
