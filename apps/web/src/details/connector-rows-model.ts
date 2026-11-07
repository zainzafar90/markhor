import type { Harness } from "../contract/agent/harness-contract.ts";
import type { McpServerState, McpState } from "../contract/agent/mcp-server-contract.ts";

/* our own bridge, not a user connector */
const OWN_SERVER = "markhor";

export type ConnectorRow = {
  name: string;
  state: McpState;
  stateText: string;
  /* null: no sign-in needed, or Authenticate starts it */
  hint: string | null;
  canAuthenticate: boolean;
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

/* only Codex lets us start sign-in */
function signInHint(harness: Harness | null): string {
  if (harness === "claude") {
    return "Run /mcp in Claude Code to sign in";
  }

  return "Sign in from the agent's own terminal";
}

export function connectorRows(
  servers: readonly McpServerState[],
  harness: Harness | null,
): ConnectorRow[] {
  return servers
    .filter((server) => server.name !== OWN_SERVER)
    .map((server) => {
      const needsAuth = server.state === "needs_auth";
      const canAuthenticate = needsAuth && harness === "codex";

      return {
        name: server.name,
        state: server.state,
        stateText: STATE_TEXT[server.state],
        hint: needsAuth && !canAuthenticate ? signInHint(harness) : null,
        canAuthenticate,
      };
    });
}
