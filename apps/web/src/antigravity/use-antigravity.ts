import { useQuery, useQueryClient, type UseQueryOptions } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import { describeServerFailure } from "../api/markhor-api.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AntigravityView } from "../contract/agent/antigravity-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import { isAntigravityBusy, type AntigravityAction } from "./antigravity-model.ts";

/* polls only while an install or sign-in runs */
const ANTIGRAVITY_POLL_MS = 1_000;

function antigravityKey(session: AppSession): readonly unknown[] {
  return familyKey(session.environment.key, "antigravity");
}

export function antigravityQuery(session: AppSession): UseQueryOptions<AntigravityView> {
  return {
    queryKey: antigravityKey(session),
    queryFn: () => apiValue(session, session.api.getAntigravity()),
    refetchInterval: (query) => (isAntigravityBusy(query.state.data) ? ANTIGRAVITY_POLL_MS : false),
    refetchOnWindowFocus: false,
    staleTime: 0,
  };
}

export type AntigravityControl = {
  view: AntigravityView | undefined;
  failed: boolean;
  working: boolean;
  problem: string | null;
  run(action: AntigravityAction): void;
  complete(url: string): void;
};

export function useAntigravity(session: AppSession): AntigravityControl {
  const client = useQueryClient();
  const query = useQuery(antigravityQuery(session));
  const [working, setWorking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  async function act(call: (() => Promise<ApiResult<AntigravityView>>) | null): Promise<void> {
    if (call === null) {
      return;
    }

    setWorking(true);
    setProblem(null);

    const result = await call();

    setWorking(false);

    if (result.kind !== "ok") {
      setProblem(describeServerFailure(result));
      return;
    }

    client.setQueryData(antigravityKey(session), result.value);
  }

  return {
    view: query.data,
    failed: query.isError && query.data === undefined,
    working,
    problem,
    run: (action) => void act(callFor(session, action)),
    complete: (url) => void act(() => session.api.completeAntigravity(url)),
  };
}

function callFor(
  session: AppSession,
  action: AntigravityAction,
): (() => Promise<ApiResult<AntigravityView>>) | null {
  switch (action) {
    case "install": {
      return () => session.api.installAntigravity();
    }
    case "sign-in": {
      return () => session.api.signInAntigravity();
    }
    case "cancel": {
      return () => session.api.cancelAntigravity();
    }
    case "check": {
      return () => session.api.getAntigravity();
    }
    case "none": {
      return null;
    }
  }
}
