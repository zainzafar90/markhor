import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { SETUP_SCRIPT } from "../contract/project-script-contract.ts";
import { scriptRunsQuery } from "./script-queries.ts";
import { ScriptRunOutput } from "./script-run-output.tsx";

/* worktree setup; failure shows but never blocks */
export function SetupRunBlock(props: { conversationId: string }): ReactElement | null {
  const session = useAppSession();
  const runs = useQuery(scriptRunsQuery(session, props.conversationId));
  const setup = runs.data?.find((run) => run.name === SETUP_SCRIPT && run.trigger === "setup");

  if (runs.error) {
    return (
      <p className="script-setup panel-muted" role="status">
        Setup status unavailable: {runs.error.message}
      </p>
    );
  }

  if (!setup) {
    return null;
  }

  return (
    <div className="script-setup">
      <ScriptRunOutput run={setup} open={setup.status !== "succeeded"} />
    </div>
  );
}
