import { useQueries } from "@tanstack/react-query";

import { archivedQuery } from "../conversations/use-conversations.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import { includingArchived } from "./onboarding-archived-facts.ts";
import { chatFacts, type ChatFacts } from "./onboarding-gate.ts";

export function useOnboardingChats(index: WorkspaceIndex, enabled: boolean): ChatFacts {
  const { sessions } = useEnvironments();
  const live = chatFacts(index.currentChats, index.allChatsSettled, index.envs);
  const check = enabled && !live.anyChats && live.current === "ready";
  const archived = useQueries({
    queries: sessions.map((session) => ({ ...archivedQuery(session), enabled: check })),
  });

  return check ? includingArchived(live, archived) : live;
}
