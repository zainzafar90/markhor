import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { agentToolsView, type AgentToolsView } from "./agent-tools-model.ts";
import { agentToolsKey, agentToolsQuery } from "./agent-tools-queries.ts";

export type AgentToolsControl = { view: AgentToolsView; change(enabled: boolean): void };

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function useAgentTools(session: AppSession, projectId: string): AgentToolsControl {
  const client = useQueryClient();
  const query = useQuery(agentToolsQuery(session, projectId));
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  async function save(enabled: boolean): Promise<void> {
    setSaving(true);
    setSaveError(null);

    try {
      const reply = await apiValue(session, session.api.setAgentTools(projectId, { enabled }));

      client.setQueryData(agentToolsKey(session.environment.key, projectId), reply);
    } catch (error) {
      setSaveError(messageOf(error));
    } finally {
      setSaving(false);
    }
  }

  const view = agentToolsView({
    enabled: query.data?.enabled,
    loadError: query.isError ? messageOf(query.error) : null,
    saving,
    saveError,
  });

  return { view, change: (enabled) => void save(enabled) };
}
