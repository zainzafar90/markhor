import { useEffect, useState } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { cachedThumbnail, loadThumbnail, type ThumbnailState } from "./thumbnail-cache.ts";

/* the server-made thumbnail, through the shared cache */
export function useAttachmentThumbnail(attachmentId: string, exists: boolean): ThumbnailState {
  const session = useAppSession();
  const key = `${session.environment.key}:${attachmentId}`;
  const [state, setState] = useState<ThumbnailState>(() => {
    const url = cachedThumbnail(key);

    return url === null ? { kind: exists ? "loading" : "missing" } : { kind: "ready", url };
  });

  useEffect(() => {
    if (!exists || state.kind !== "loading") {
      return;
    }

    let live = true;

    void loadThumbnail(key, () => session.api.attachmentBytes(attachmentId, "thumbnail")).then(
      (next) => {
        if (live) {
          setState(next);
        }
      },
    );

    return () => {
      live = false;
    };
  }, [attachmentId, exists, key, session.api, state.kind]);

  return state;
}
