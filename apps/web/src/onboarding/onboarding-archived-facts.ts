import type { ChatFacts } from "./onboarding-gate.ts";

export type ArchivedFacts = {
  isPending: boolean;
  isError: boolean;
  data?: readonly unknown[];
};

export function includingArchived(live: ChatFacts, archived: readonly ArchivedFacts[]): ChatFacts {
  const current = archived[0];

  if (live.anyChats || live.current !== "ready" || current === undefined) {
    return live;
  }

  let status: ChatFacts["current"] = "ready";

  if (current.isPending) {
    status = "pending";
  } else if (current.isError) {
    status = "failed";
  }

  return {
    current: status,
    settled: live.settled && archived.every((query) => !query.isPending),
    anyChats: archived.some((query) => (query.data?.length ?? 0) > 0),
  };
}
