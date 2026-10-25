import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { warmChatsQuery } from "./warm-queries.ts";

/* quiet: nothing while loading, failed or off */
export function WarmChatRow(props: { conversationId: string }): ReactElement | null {
  const query = useQuery(warmChatsQuery(useAppSession()));
  const reply = query.data;

  if (!reply?.enabled) {
    return null;
  }

  const warm = reply.warm.includes(props.conversationId);

  return (
    <div className="detail-row">
      <dt className="label">Agent</dt>
      <dd>
        {warm ? (
          <>
            Warm
            <span className="panel-muted"> · ready for the next message</span>
          </>
        ) : (
          <span className="panel-muted">Starts with the next message</span>
        )}
      </dd>
    </div>
  );
}
