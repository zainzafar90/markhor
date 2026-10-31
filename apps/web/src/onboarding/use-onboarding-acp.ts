import { useQueries } from "@tanstack/react-query";
import { useMemo } from "react";

import { antigravityQuery } from "../antigravity/use-antigravity.ts";
import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { AntigravityView } from "../contract/agent/antigravity-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import { acpEntries, type AcpEntry } from "./onboarding-acp-model.ts";

async function listedAgents(session: AppSession): Promise<AcpAgent[]> {
  const info = await apiValue(session, session.api.getEnvironment());

  return info.acp_agents;
}

function dataOf<T>(results: readonly { data: T | undefined }[]): (T | undefined)[] {
  return results.map((result) => result.data);
}

/* ACP agents per machine, in session order; empty until they answer */
export function useOnboardingAcp(
  sessions: readonly AppSession[],
  enabled: readonly boolean[],
): readonly (readonly AcpEntry[])[] {
  const listed = useQueries({
    queries: sessions.map((session, index) => ({
      queryKey: familyKey(session.environment.key, "acp-agents"),
      queryFn: () => listedAgents(session),
      enabled: enabled[index] === true,
      refetchOnWindowFocus: false,
      staleTime: 30_000,
    })),
    combine: dataOf<AcpAgent[]>,
  });
  const antigravity = useQueries({
    queries: sessions.map((session, index) => ({
      ...antigravityQuery(session),
      enabled: enabled[index] === true,
    })),
    combine: dataOf<AntigravityView>,
  });

  return useMemo(
    () => sessions.map((_, index) => acpEntries(listed[index] ?? [], antigravity[index])),
    [sessions, listed, antigravity],
  );
}
