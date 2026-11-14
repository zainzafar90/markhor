type AgentToolsInput = {
  enabled: boolean | undefined;
  show: boolean | undefined;
  ownMcp: boolean | undefined;
  loadError: string | null;
  saving: boolean;
  saveError: string | null;
};

export type AgentToolsView = {
  enabled: boolean;
  show: boolean;
  ownMcp: boolean;
  disabled: boolean;
  ownMcpDisabled: boolean;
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
  const enabled = input.enabled ?? false;
  const show = input.show ?? false;
  const disabled = input.enabled === undefined || input.saving;

  return {
    enabled,
    show,
    ownMcp: input.ownMcp ?? false,
    disabled,
    /* no effect without a tool server */
    ownMcpDisabled: disabled || (!enabled && !show),
    status: statusOf(loading, input.saving),
    problem: input.saveError ?? input.loadError,
  };
}
