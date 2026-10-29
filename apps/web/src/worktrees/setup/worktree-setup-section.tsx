import type { ReactElement } from "react";

import { SetupRunBlock } from "../../scripts/setup-run-block.tsx";
import { WorktreeSetupCard } from "./worktree-setup-card.tsx";

/* stages first, then the setup script's own output */
export function WorktreeSetupSection(props: { conversationId: string }): ReactElement {
  return (
    <>
      <WorktreeSetupCard conversationId={props.conversationId} />
      <SetupRunBlock conversationId={props.conversationId} />
    </>
  );
}
