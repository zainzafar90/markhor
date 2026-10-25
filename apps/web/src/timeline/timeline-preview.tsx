import { useQuery } from "@tanstack/react-query";
import type { CSSProperties, ReactElement } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";

export type PreviewSpot = { ordinal: number; top: number; turns: number };

/* never catches the pointer, so text stays selectable */
export function TimelinePreview(props: {
  conversationId: string;
  spot: PreviewSpot;
}): ReactElement {
  const session = useAppSession();
  const { conversationId, spot } = props;
  const preview = useQuery({
    queryKey: ["turn-preview", conversationId, spot.ordinal],
    staleTime: Infinity,
    queryFn: async () => {
      const result = await session.api.turnPreview(conversationId, spot.ordinal);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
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
