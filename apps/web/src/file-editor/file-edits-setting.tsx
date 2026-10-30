import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import { SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";

export function FileEditsSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const key = familyKey(session.environment.key, "file-edits");
  const query = useQuery({
    queryKey: key,
    queryFn: () => apiValue(session, session.api.getFileEdits()),
  });
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function change(enabled: boolean): Promise<void> {
    setSaving(true);
    setProblem(null);

    try {
      client.setQueryData(key, await apiValue(session, session.api.setFileEdits({ enabled })));
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <SettingsRow
        title="Allow file edits"
        note="Lets any paired device save changes to files in chat folders. A save never replaces newer changes unless you confirm."
      >
        <SettingsSwitch
          label="Allow file edits"
          checked={query.data?.enabled ?? false}
          disabled={query.data === undefined || saving}
          onChange={(enabled) => void change(enabled)}
        />
      </SettingsRow>
      {shown && <SettingsProblem>{shown}</SettingsProblem>}
    </>
  );
}
