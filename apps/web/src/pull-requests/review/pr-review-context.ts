import { createContext, use } from "react";

import type { PrDraftBody } from "../../contract/git/pull-request-draft-contract.ts";
import type { PrLineComment, PrVerdict } from "../../contract/git/pull-request-write-contract.ts";

export type ReviewAddResult = { kind: "added" } | { kind: "full" | "loading"; message: string };

export type PrReview = {
  draft: PrDraftBody;
  posting: boolean;
  comments: readonly PrLineComment[];
  saved: boolean;
  saveError: string | null;
  add(comment: PrLineComment): ReviewAddResult;
  remove(index: number): void;
  setSummary(text: string): void;
  setVerdict(verdict: PrVerdict | null): void;
  discard(): Promise<boolean>;
  post(send: (revision: number | null) => Promise<boolean>): Promise<boolean>;
};

export const PrReviewContext = createContext<PrReview | null>(null);

export function usePrReview(): PrReview {
  const review = use(PrReviewContext);

  if (review === null) {
    throw new Error("a review form needs its review provider");
  }

  return review;
}
