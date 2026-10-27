import { useQuery } from "@tanstack/react-query";
import type { CSSProperties, ReactElement } from "react";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import { turnPreviewKey } from "../environments/env-query-keys.ts";
import { previewStaleMs } from "./timeline-preview-stale.ts";

export type PreviewSpot = { ordinal: number; top: number; turns: number; latest: boolean };

/* never catches the pointer, so text stays selectable */
export function TimelinePreview(props: {
  conversationId: string;
  spot: PreviewSpot;
}): ReactElement {
  const session = useAppSession();
  const { conversationId, spot } = props;
  const preview = useQuery({
    queryKey: turnPreviewKey(session.environment.key, conversationId, spot.ordinal),
    staleTime: (query) => previewStaleMs(spot.latest, query.state.data),
    queryFn: () => apiValue(session, session.api.turnPreview(conversationId, spot.ordinal)),
  });
  const style: CSSProperties = { top: spot.top };

  return (
    <div className="timeline-preview" style={style} role="tooltip">
      {preview.isPending && <p className="timeline-preview-note">Loading…</p>}
      {preview.isError && (
        <p className="timeline-preview-note">Preview failed: {preview.error.message}</p>
      )}
      {preview.data && (
        <>
          <p className="timeline-preview-prompt">{preview.data.prompt}</p>
          {preview.data.reply !== null && (
            <p className="timeline-preview-reply">{preview.data.reply}</p>
          )}
          {spot.turns > 1 && (
            <p className="timeline-preview-note">+{spot.turns - 1} more prompts here</p>
          )}
        </>
      )}
    </div>
  );
}
