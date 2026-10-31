import { failureMessage } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { AgentModels } from "../contract/model-list-contract.ts";

export async function fetchAgentModels(
  session: Pick<AppSession, "api" | "reportUnauthorized">,
  harness: Harness,
  acpAgent: string | null = null,
): Promise<AgentModels> {
  const result = await session.api.listModels(harness, acpAgent);

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  const agent = result.value.agents.find((each) => each.harness === harness);

  if (!agent) {
    throw new Error(`the server listed no ${harness} models`);
  }

  return agent;
}
