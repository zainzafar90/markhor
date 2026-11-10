import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";

import { apiValue } from "../../api/api-value.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { envRootKey } from "../../environments/env-query-keys.ts";
import { themeStore } from "../theme-store.ts";
import { useThemeState } from "../use-theme-choice.ts";
import { publishedBody, type SetPublishedTheme } from "./published-theme-contract.ts";
import { shareableTheme } from "./published-theme-pick.ts";
import type { Theme } from "../theme-roles.ts";

type Sharing = {
  /* the chosen custom theme that could be shared */
  local: Theme | null;
  saving: boolean;
  problem: string | null;
  share(theme: Theme): void;
  stop(): void;
};

/* loads shared theme into the store */
export function usePublishedTheme(): Sharing {
  const session = useAppSession();
  const client = useQueryClient();
  const state = useThemeState();
  const key = [...envRootKey(session.environment.key), "published-theme"];
  const query = useQuery({
    queryKey: key,
    queryFn: () => apiValue(session, session.api.getPublishedTheme()),
    staleTime: 0,
  });
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const shared = query.data;
  const chosen = state.choice.kind === "named" ? state.choice.name : null;

  useEffect(() => {
    if (shared !== undefined) {
      themeStore.setPublished(shared.theme);
    }
  }, [shared]);

  async function send(body: SetPublishedTheme): Promise<void> {
    setSaving(true);
    setProblem(null);

    try {
      const saved = await apiValue(session, session.api.setPublishedTheme(body));

      await client.cancelQueries({ queryKey: key });
      client.setQueryData(key, saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    } finally {
      setSaving(false);
    }
  }

  return {
    local: shareableTheme(chosen, state.custom),
    saving,
    problem: problem ?? (query.isError ? query.error.message : null),
    share: (theme) => void send({ theme: publishedBody(theme) }),
    stop: () => void send({ theme: null }),
  };
}
