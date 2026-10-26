import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useId, useState, type ReactElement } from "react";

import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { FileEditsReply } from "../contract/file-write-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

async function valueOf(
  session: AppSession,
  call: Promise<ApiResult<FileEditsReply>>,
): Promise<FileEditsReply> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function FileEditsSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const id = useId();
  const client = useQueryClient();
  const key = familyKey(session.environment.key, "file-edits");
  const query = useQuery({
    queryKey: key,
    queryFn: () => valueOf(session, session.api.getFileEdits()),
  });
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function change(enabled: boolean): Promise<void> {
    setSaving(true);
    setProblem(null);

    try {
      client.setQueryData(key, await valueOf(session, session.api.setFileEdits({ enabled })));
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="env-warm">
      <label htmlFor={id}>Allow file edits</label>
      <input
        id={id}
        type="checkbox"
        checked={query.data?.enabled ?? false}
        disabled={query.data === undefined || saving}
        onChange={(event) => void change(event.target.checked)}
      />
      <p className="env-meta">
        Lets any paired device save changes to files in chat folders. A save never replaces changes
        made since the file was opened unless you confirm.
      </p>
      {shown && (
        <p className="form-error" role="alert">
          {shown}
        </p>
      )}
    </div>
  );
}
