import type { ReactElement } from "react";

import { useFailedSetupRun } from "../../scripts/setup-run.ts";
import { WorktreeSetupCard } from "./worktree-setup-card.tsx";

export function WorktreeSetupSection(props: { conversationId: string }): ReactElement {
  const failedRun = useFailedSetupRun(props.conversationId);

  return <WorktreeSetupCard conversationId={props.conversationId} failedRun={failedRun} />;
}
