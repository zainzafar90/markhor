import type { ReactElement } from "react";

import type { AppSession } from "../../app/app-session.ts";
import { SetupRow } from "../onboarding-row.tsx";
import { importCopy, importable, type ImportView } from "./onboarding-import-model.ts";
import { useImportCandidates, useImportRun } from "./use-onboarding-import.ts";

function viewOf(
  query: ReturnType<typeof useImportCandidates>,
  rows: ReturnType<typeof importable>,
): ImportView {
  if (query.isPending) {
    return { kind: "pending" };
  }

  if (query.isError) {
    return { kind: "failed", message: query.error.message };
  }

  return rows.length === 0
    ? { kind: "empty" }
    : { kind: "ready", rows, more: query.data.truncated };
}

/* scans only once the step opens */
export function OnboardingImport(props: { session: AppSession }): ReactElement {
  const query = useImportCandidates(props.session);
  const rows = importable(query.data?.candidates ?? []);
  const run = useImportRun(props.session, rows);
  const copy = importCopy(viewOf(query, rows));
  const retrying = query.isError;
  const busy = run.busy || query.isFetching;

  return (
    <ul className="setup-rows" aria-busy={busy}>
      <SetupRow label={copy.label} note={run.failure ?? copy.note}>
        {copy.action !== null && (
          <button
            type="button"
            className="button"
            disabled={busy}
            onClick={retrying ? () => void query.refetch() : run.run}
          >
            {run.busy ? "Importing…" : copy.action}
          </button>
        )}
      </SetupRow>
    </ul>
  );
}
