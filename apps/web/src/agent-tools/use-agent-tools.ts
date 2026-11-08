import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import { agentToolsView, type AgentToolsView } from "./agent-tools-model.ts";
import { agentToolsQuery } from "./agent-tools-queries.ts";
import { saveAgentTools } from "./agent-tools-save.ts";

type AgentToolsControl = { view: AgentToolsView; change(enabled: boolean): void };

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

    setSaveError(await saveAgentTools(session, client, projectId, enabled));
    setSaving(false);
  }

  const view = agentToolsView({
    enabled: query.data?.enabled,
    loadError: query.isError ? messageOf(query.error) : null,
    saving,
    saveError,
  });

  return { view, change: (enabled) => void save(enabled) };
}
