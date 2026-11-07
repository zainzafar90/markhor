import type { Harness } from "../contract/agent/harness-contract.ts";
import type { McpServerState, McpState } from "../contract/agent/mcp-server-contract.ts";

/* our own bridge, not a user connector */
const OWN_SERVER = "markhor";

export type ConnectorRow = {
  name: string;
  state: McpState;
  stateText: string;
  /* null: no sign-in needed */
  hint: string | null;
};

const STATE_TEXT: Record<McpState, string> = {
  connected: "Connected",
  pending: "Connecting",
  failed: "Failed",
  needs_auth: "Needs sign-in",
  disabled: "Disabled",
  unknown: "Unknown",
  removed: "Removed",
};

/* neither agent lets us start sign-in */
function signInHint(name: string, harness: Harness | null): string {
  if (harness === "claude") {
    return "Run /mcp in Claude Code to sign in";
  }

  if (harness === "codex") {
    return `Run codex mcp login ${name} in a terminal`;
  }

  return "Sign in from the agent's own terminal";
}

export function connectorRows(
  servers: readonly McpServerState[],
  harness: Harness | null,
): ConnectorRow[] {
  return servers
    .filter((server) => server.name !== OWN_SERVER)
    .map((server) => ({
      name: server.name,
      state: server.state,
      stateText: STATE_TEXT[server.state],
      hint: server.state === "needs_auth" ? signInHint(server.name, harness) : null,
    }));
}
