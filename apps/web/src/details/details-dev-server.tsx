import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { previewServersQuery } from "../preview/preview-queries.ts";
import type { PanelTab } from "../shell/panel-memory.ts";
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
    <DetailsSection
      title="Dev server"
      aside={
        <>
          <span className="details-dot" aria-hidden="true" />
          <span className="details-mono">:{server.port}</span>
          <button
            type="button"
            className="details-quiet"
            onClick={() => props.onOpenTab("terminal")}
          >
            Logs
          </button>
          <button
            type="button"
            className="details-accent"
            onClick={() => props.onOpenTab("preview")}
          >
            Open
          </button>
        </>
      }
    >
      {null}
    </DetailsSection>
  );
}
