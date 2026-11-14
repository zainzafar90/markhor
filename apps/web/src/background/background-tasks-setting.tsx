import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { BackgroundTasksSettings } from "../contract/conversation/background-tasks-contract.ts";
import { backgroundTasksKey } from "../environments/env-query-keys.ts";
import { SettingsGroup, SettingsProblem, SettingsRow } from "../settings/page/settings-row.tsx";
import { SettingsSwitch } from "../settings/page/settings-switch.tsx";
import { backgroundTasksQuery } from "./background-tasks-queries.ts";

const NOTE =
  "Lists the commands and sub-agents an agent leaves running after its turn. OpenCode is checked every 30 seconds while it has sub-agents.";

const AGENTS: readonly { key: keyof BackgroundTasksSettings; label: string }[] = [
  { key: "claude", label: "Claude Code" },
  { key: "codex", label: "Codex" },
  { key: "opencode", label: "OpenCode" },
];

/* per server; saving sends all three */
export function BackgroundTasksSetting(props: { session: AppSession }): ReactElement {
  const { session } = props;
  const client = useQueryClient();
  const query = useQuery(backgroundTasksQuery(session));
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const reply = query.data;
  const shown = problem ?? (query.isError ? query.error.message : null);

  async function change(key: keyof BackgroundTasksSettings, value: boolean): Promise<void> {
    if (reply === undefined) {
      return;
    }

    setSaving(true);
    setProblem(null);

    try {
      const next: BackgroundTasksSettings = {
        claude: reply.claude,
        codex: reply.codex,
        opencode: reply.opencode,
        [key]: value,
      };
      const saved = await apiValue(session, session.api.setBackgroundTasks(next));

      client.setQueryData(backgroundTasksKey(session.environment.key), saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return (
    <SettingsGroup title="Show background tasks" note={NOTE}>
      {AGENTS.map((agent) => (
        <SettingsRow key={agent.key} title={agent.label}>
          <SettingsSwitch
            label={`Show background tasks for ${agent.label}`}
            checked={reply?.[agent.key] ?? false}
            disabled={reply === undefined || saving}
            onChange={(value) => void change(agent.key, value)}
          />
        </SettingsRow>
      ))}
      {shown && <SettingsProblem>{shown}</SettingsProblem>}
    </SettingsGroup>
  );
}
