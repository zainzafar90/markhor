import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import { SETUP_SCRIPT, type ScriptRun } from "../contract/workspace/project-script-contract.ts";
import { scriptRunsQuery } from "./script-queries.ts";

/* failed setup only; success and running stay quiet */
export function useFailedSetupRun(conversationId: string): ScriptRun | null {
  const session = useAppSession();
  const runs = useQuery(scriptRunsQuery(session, conversationId));
  const setup = runs.data?.find((run) => run.name === SETUP_SCRIPT && run.trigger === "setup");

  if (!setup || setup.status === "succeeded" || setup.status === "running") {
    return null;
  }

  return setup;
}
