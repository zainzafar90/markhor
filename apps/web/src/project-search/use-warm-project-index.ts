import { useEffect } from "react";

import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";

export function useWarmProjectIndex(conversationId: string | null, envKey: string | null): void {
  const environments = useEnvironments();
  const session = envKey === null ? null : sessionFor(environments, envKey);

  useEffect(() => {
    if (conversationId === null || session === null) {
      return;
    }

    /* a hint; search works without it */
    void session.api.warmProjectSearch(conversationId);
  }, [conversationId, session]);
}
