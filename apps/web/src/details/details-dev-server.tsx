import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { previewServersQuery } from "../preview/preview-queries.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
import { DetailsRow } from "./details-row.tsx";
import { DetailsSection } from "./details-section.tsx";

/* ponytail: no latest-preview thumbnail until previews are stored */
export function DetailsDevServer(props: {
  conversationId: string;
  onOpenTab(tab: PanelTab): void;
}): ReactElement | null {
  const session = useAppSession();
  const query = useQuery(previewServersQuery(session, props.conversationId));
  const server = query.data?.servers[0];

  if (server === undefined) {
    return null;
  }

  return (
    <DetailsSection title="Dev server">
      <DetailsRow
        icon={<span className="details-dot" aria-hidden="true" />}
        label={<span className="details-mono">:{server.port}</span>}
        action={
          <>
            <button
              type="button"
              className="details-text-button"
              onClick={() => props.onOpenTab("terminal")}
            >
              Logs
            </button>
            <button
              type="button"
              className="details-text-button"
              onClick={() => props.onOpenTab("preview")}
            >
              Open
            </button>
          </>
        }
      />
    </DetailsSection>
  );
}
