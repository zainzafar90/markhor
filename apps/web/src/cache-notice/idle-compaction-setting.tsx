import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { IdleCompactionMode } from "../contract/cache/idle-compaction-contract.ts";
import { idleCompactionKey } from "../environments/env-query-keys.ts";
import { SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import { SettingsSelect } from "../settings/page/settings-select.tsx";
import { idleCompactionQuery } from "./idle-compaction-queries.ts";

const NOTE =
  "A Claude chat that sat idle past its cache, with a big context, is compacted before your next message is sent.";

const CHOICES = [
  { value: "on_return", label: "When you return" },
  { value: "never", label: "Never" },
] as const;

/* per server */
export function IdleCompactionSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(idleCompactionQuery(session));
  const [problem, setProblem] = useState<string | null>(null);
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function change(mode: IdleCompactionMode): Promise<void> {
    setProblem(null);

    try {
      const saved = await apiValue(session, session.api.setIdleCompaction(mode));

      client.setQueryData(idleCompactionKey(session.environment.key), saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <>
      <SettingsRow title="Compact idle chats" note={NOTE}>
        <SettingsSelect
          label="Compact idle chats"
          choices={CHOICES}
          value={query.data?.mode ?? "on_return"}
          onChange={(mode) => void change(mode)}
        />
      </SettingsRow>
      {shown && <SettingsProblem>{shown}</SettingsProblem>}
    </>
  );
}
