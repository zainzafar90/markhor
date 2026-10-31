import { useQueries, useQueryClient, type UseQueryResult } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";

import { agentsQuery, refreshAgents } from "../agents/agents-queries.ts";
import type { AgentCliList } from "../contract/agent/agent-cli-contract.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import type { Machine } from "./onboarding-agents-model.ts";
import { planOf, type MachineInfo } from "./onboarding-machines-model.ts";
import { useOnboardingAcp } from "./use-onboarding-acp.ts";
import { SLOW_SCAN_MS, scanOf, type QueryFacts } from "./onboarding-scan-model.ts";

type Facts = Pick<QueryFacts, "status" | "agents" | "error">;

/* keeps results stable across renders, so the machines memo can hit */
function factsOf(results: readonly UseQueryResult<AgentCliList>[]): Facts[] {
  return results.map((result) => ({
    status: result.status,
    agents: result.data?.agents,
    error: result.error?.message ?? null,
  }));
}

export type OnboardingScan = {
  machines: readonly Machine[];
  /* a rescan problem per machine key */
  problems: ReadonlyMap<string, string>;
  rescan(key: string): void;
};

/* one clock for all scans, started when they start */
function useSlow(scanning: boolean): boolean {
  const [slow, setSlow] = useState(false);

  useEffect(() => {
    if (!scanning) {
      return undefined;
    }

    const timer = window.setTimeout(() => setSlow(true), SLOW_SCAN_MS);

    return () => window.clearTimeout(timer);
  }, [scanning]);

  return slow;
}

/* starts when enabled, one step early, so rows are there on arrival */
export function useOnboardingScan(infos: readonly MachineInfo[], enabled: boolean): OnboardingScan {
  const { sessions } = useEnvironments();
  const client = useQueryClient();
  const [rescanning, setRescanning] = useState<ReadonlySet<string>>(new Set());
  const [problems, setProblems] = useState<ReadonlyMap<string, string>>(new Map());
  const plans = useMemo(() => infos.map(planOf), [infos]);
  const results = useQueries({
    queries: sessions.map((session, index) => ({
      ...agentsQuery(session),
      enabled: enabled && plans[index] === "scan",
    })),
    combine: factsOf,
  });
  const acp = useOnboardingAcp(
    sessions,
    plans.map((plan) => enabled && plan === "scan"),
  );
  const slow = useSlow(enabled);

  const machines = useMemo(
    (): Machine[] =>
      infos.map((info, index) => {
        const result = results[index];
        const scan = scanOf(plans[index] ?? "unreachable", {
          status: result?.status ?? "pending",
          agents: result?.agents,
          error: result?.error ?? null,
          rescanning: rescanning.has(info.key),
          slow,
        });

        return { key: info.key, label: info.label, scan, acp: acp[index] ?? [] };
      }),
    [infos, plans, results, acp, rescanning, slow],
  );

  function rescan(key: string): void {
    const session = sessions.find((each) => each.environment.key === key);

    if (session === undefined) {
      return;
    }

    setRescanning((current) => new Set(current).add(key));
    setProblems((current) => new Map([...current].filter(([each]) => each !== key)));
    refreshAgents(session, client)
      .catch((error: unknown) => {
        const message = error instanceof Error ? error.message : "The scan failed.";

        setProblems((current) => new Map(current).set(key, message));
      })
      .finally(() => {
        setRescanning((current) => new Set([...current].filter((each) => each !== key)));
      });
  }

  return { machines, problems, rescan };
}
