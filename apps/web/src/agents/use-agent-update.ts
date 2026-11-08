import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { describeServerFailure } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AgentCliView, AgentUpdateView } from "../contract/agent/agent-cli-contract.ts";
import { updatesHere } from "./agent-card-model.ts";
import { agentUpdateKey, agentUpdateQuery, invalidateAgents } from "./agents-queries.ts";

export type AgentUpdateControl = {
  update: AgentUpdateView | null;
  starting: boolean;
  problem: string | null;
  start(): void;
};

export function latestUpdate(
  polled: AgentUpdateView | undefined,
  listed: AgentUpdateView | null,
): AgentUpdateView | null {
  if (polled === undefined) {
    return listed;
  }

  if (listed === null) {
    return polled;
  }

  return polled.started_at >= listed.started_at ? polled : listed;
}

export function useAgentUpdate(session: AppSession, view: AgentCliView): AgentUpdateControl {
  const client = useQueryClient();
  const envKey = session.environment.key;
  const [started, setStarted] = useState(false);
  const [starting, setStarting] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const following =
    updatesHere(session.environment) && (started || view.update?.outcome === "running");
  const polled = useQuery(
    agentUpdateQuery(session, view.harness, following, () => {
      setStarted(false);
      void invalidateAgents(client, envKey);
    }),
  );

  async function start(): Promise<void> {
    setStarting(true);
    setProblem(null);

    const result = await session.api.startAgentUpdate(view.harness);

    setStarting(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    client.setQueryData(agentUpdateKey(envKey, view.harness), result.value.update);
    setStarted(true);
  }

  return {
    update: latestUpdate(polled.data, view.update),
    starting,
    problem,
    start: () => void start(),
  };
}
