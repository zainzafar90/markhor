type AgentToolsInput = {
  enabled: boolean | undefined;
  show: boolean | undefined;
  loadError: string | null;
  saving: boolean;
  saveError: string | null;
};

export type AgentToolsView = {
  enabled: boolean;
  show: boolean;
  disabled: boolean;
  status: string | null;
  problem: string | null;
};

function statusOf(loading: boolean, saving: boolean): string | null {
  if (loading) {
    return "Loading…";
  }

  return saving ? "Saving…" : null;
}

/* an unread setting never shows as off */
export function agentToolsView(input: AgentToolsInput): AgentToolsView {
  const loading = input.enabled === undefined && input.loadError === null;

  return {
    enabled: input.enabled ?? false,
    show: input.show ?? false,
    disabled: input.enabled === undefined || input.saving,
    status: statusOf(loading, input.saving),
    problem: input.saveError ?? input.loadError,
  };
}
