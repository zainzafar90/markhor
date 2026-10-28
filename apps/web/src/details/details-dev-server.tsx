import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import { chatKey } from "../environments/env-query-keys.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { DetailsSection } from "./details-section.tsx";

const serversKey = chatKey("details-servers");
const REFRESH_MS = 15_000;

/* ponytail: no latest-preview thumbnail until previews are stored */
export function DetailsDevServer(props: {
  conversationId: string;
  onOpenTab(tab: PanelTab): void;
}): ReactElement | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: serversKey(session.environment.key, props.conversationId),
    queryFn: () => apiValue(session, session.api.listPreviewServers(props.conversationId)),
    refetchInterval: REFRESH_MS,
  });
  const server = query.data?.servers[0];

  if (server === undefined) {
    return null;
  }

  return (
    <DetailsSection title="Dev server">
      <div className="details-row">
        <span className="details-dot" aria-hidden="true" />
        <span className="details-row-text details-mono">localhost:{server.port}</span>
        <button type="button" className="button small" onClick={() => props.onOpenTab("terminal")}>
          Logs
        </button>
        <button type="button" className="button small" onClick={() => props.onOpenTab("preview")}>
          Open
        </button>
      </div>
    </DetailsSection>
  );
}
