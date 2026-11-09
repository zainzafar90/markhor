import { useMemo } from "react";

import { sessionFor, useEnvironments } from "../../environments/environments-context.tsx";
import type { ImageFetch } from "./share-images.ts";
import type { ShareOptions } from "../share-options.ts";

/* images of the exported range */
export function useShareImageFetch(
  envKey: string,
  conversationId: string,
  options: ShareOptions,
): ImageFetch | null {
  const environments = useEnvironments();
  const session = sessionFor(environments, envKey);
  const { from, to } = options.range;

  return useMemo(() => {
    if (!session) {
      return null;
    }

    const range = {
      ...(from !== null && { from_ordinal: from }),
      ...(to !== null && { to_ordinal: to }),
    };

    return (index) => session.api.shareImage(conversationId, index, range);
  }, [session, conversationId, from, to]);
}
