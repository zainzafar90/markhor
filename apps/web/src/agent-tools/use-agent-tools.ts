import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ProjectAgentTools } from "../contract/agent/agent-tools-contract.ts";
import { agentToolsView, type AgentToolsView } from "./agent-tools-model.ts";
import { agentToolsQuery } from "./agent-tools-queries.ts";
import { saveAgentTools } from "./agent-tools-save.ts";

type AgentToolsControl = { view: AgentToolsView; change(patch: Partial<ProjectAgentTools>): void };

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function useAgentTools(session: AppSession, projectId: string): AgentToolsControl {
  const client = useQueryClient();
  const query = useQuery(agentToolsQuery(session, projectId));
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  async function save(body: ProjectAgentTools): Promise<void> {
    setSaving(true);
    setSaveError(null);

    setSaveError(await saveAgentTools(session, client, projectId, body));
    setSaving(false);
  }

  const view = agentToolsView({
    enabled: query.data?.enabled,
    show: query.data?.show,
    ownMcp: query.data?.own_mcp,
    loadError: query.isError ? messageOf(query.error) : null,
    saving,
    saveError,
  });

  /* every save sends all switches */
  function change(patch: Partial<ProjectAgentTools>): void {
    void save({ enabled: view.enabled, show: view.show, own_mcp: view.ownMcp, ...patch });
  }

  return { view, change };
}
