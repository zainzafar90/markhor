import type { ReactElement } from "react";

import { ServerIcon } from "../art/details-icons.tsx";
import { useChatContext } from "../context/use-chat-context.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { connectorRows } from "./connector-rows-model.ts";
import { ConnectorAuthenticate } from "./connector-authenticate.tsx";
import { DetailsRow } from "./details-row.tsx";
import { DetailsSection } from "./details-section.tsx";

/* agent's reported MCP servers; hidden when none */
export function DetailsConnectors(props: {
  conversationId: string;
  listed: boolean;
  harness: Harness | null;
}): ReactElement | null {
  const { mcpServers } = useChatContext(props.conversationId, props.listed);
  const rows = connectorRows(mcpServers, props.harness);

  if (rows.length === 0) {
    return null;
  }

  return (
    <DetailsSection title="Connectors">
      <ul className="details-list">
        {rows.map((row) => (
          <li key={row.name}>
            <DetailsRow
              icon={<ServerIcon size={16} />}
              label={row.name}
              action={<span className="details-faint">{row.stateText}</span>}
            />
            {row.canAuthenticate && (
              <ConnectorAuthenticate conversationId={props.conversationId} server={row.name} />
            )}
            {row.hint !== null && (
              <p className="details-faint details-connector-hint">{row.hint}</p>
            )}
          </li>
        ))}
      </ul>
    </DetailsSection>
  );
}
