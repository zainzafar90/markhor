import { createContext, use } from "react";

import type { PrDetail } from "../../contract/git/pull-request-detail-contract.ts";

/* head is the one the user is viewing */
export type PrScope = {
  projectId: string;
  number: number;
  head: string;
  detail: PrDetail;
  envLabel: string;
  online: boolean;
  /* null in the project list: no chat */
  conversationId: string | null;
  reload(): void;
};

export const PrScopeContext = createContext<PrScope | null>(null);

export function usePrScope(): PrScope {
  const scope = use(PrScopeContext);

  if (scope === null) {
    throw new Error("a pull request form needs its pull request view");
  }

  return scope;
}
