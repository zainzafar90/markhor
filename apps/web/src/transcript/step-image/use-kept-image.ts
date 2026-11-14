import { useEffect, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { createThumbnailLoader, type ThumbnailState } from "../../attachments/thumbnail-cache.ts";
import type { AttachmentRef } from "../../contract/workspace/attachment-contract.ts";

/* full images need a roomier cache */
const KEPT_IMAGE_BUDGET_BYTES = 16 * 1024 * 1024;

const kept = createThumbnailLoader(KEPT_IMAGE_BUDGET_BYTES);

export const cachedKeptImage = kept.cached;

/* fetches only when near the screen */
export function useKeptImage(image: AttachmentRef, near: boolean): ThumbnailState {
  const session = useAppSession();
  const id = image.attachment_id;
  const key = `${session.environment.key}:${id}`;
  const [state, setState] = useState<ThumbnailState>(() => {
    const url = kept.cached(key);

    return url === null ? { kind: "loading" } : { kind: "ready", url };
  });

  useEffect(() => {
    if (!near || state.kind !== "loading") {
      return;
    }

    let live = true;

    void kept
      .load(key, () => session.api.attachmentBytes(id, "content"))
      .then((next) => {
        if (live) {
          setState(next);
        }
      });

    return () => {
      live = false;
    };
  }, [id, key, near, session.api, state.kind]);

  return state;
}
