import { useQuery, useQueryClient, type UseQueryResult } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";

import { apiValue } from "../../api/api-value.ts";
import { uuidV7 } from "../../api/uuid-v7.ts";
import type { AppSession } from "../../app/app-session.ts";
import type {
  ImportCandidate,
  ImportCandidates,
} from "../../contract/transfer/session-import-contract.ts";
import { familyKey } from "../../environments/env-query-keys.ts";
import { staleKeys } from "../../environments/env-invalidation.ts";
import { workspaceErrorCopy } from "../../errors/workspace-error-copy.ts";

function candidatesKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "import-candidates");
}

/* one scan per visit */
export function useImportCandidates(session: AppSession): UseQueryResult<ImportCandidates> {
  return useQuery({
    queryKey: candidatesKey(session.environment.key),
    queryFn: () => apiValue(session, session.api.importCandidates()),
    refetchOnWindowFocus: false,
    retry: false,
    staleTime: Infinity,
  });
}

export type ImportRun = { busy: boolean; failure: string | null; run(): void };

/* same id on retry, no duplicates */
export function useImportRun(session: AppSession, rows: readonly ImportCandidate[]): ImportRun {
  const client = useQueryClient();
  const ids = useRef(new Map<string, string>());
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);

  const run = useCallback(() => {
    setBusy(true);
    setFailure(null);
    void openEach(session, rows, ids.current).then((message) => {
      staleKeys(session.environment.key, null).forEach(
        (queryKey) => void client.invalidateQueries({ queryKey }),
      );
      void client.invalidateQueries({ queryKey: candidatesKey(session.environment.key) });
      setBusy(false);
      setFailure(message);
    });
  }, [client, rows, session]);

  return { busy, failure, run };
}

/* stops at first failure */
async function openEach(
  session: AppSession,
  rows: readonly ImportCandidate[],
  ids: Map<string, string>,
): Promise<string | null> {
  for (const row of rows) {
    const projectId = ids.get(row.path) ?? uuidV7();

    ids.set(row.path, projectId);

    const result = await session.api.openProject({
      project_id: projectId,
      path: row.path,
      name: null,
      default_harness: null,
    });

    if (result.kind !== "ok") {
      return `${row.title}: ${workspaceErrorCopy(result, { envLabel: session.environment.label })}`;
    }
  }

  return null;
}
