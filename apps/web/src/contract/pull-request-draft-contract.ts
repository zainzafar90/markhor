import { readExact, readUuid } from "./contract-reader.ts";
import {
  PR_VERDICTS,
  readPrLineComment,
  type PrLineComment,
  type PrVerdict,
} from "./pull-request-write-contract.ts";

export const PR_DRAFT_KINDS = ["comment", "reply", "review"] as const;

export type PrDraftKind = (typeof PR_DRAFT_KINDS)[number];

/* what a client keeps for one unsent comment, reply or review */
export type PrDraftBody = {
  kind: PrDraftKind;
  /* the thread a reply answers; null for the other kinds */
  thread_id: string | null;
  text: string;
  /* review only */
  verdict: PrVerdict | null;
  /* the head the review was written against; review only */
  head: string | null;
  line_comments: PrLineComment[];
};

export type PrDraft = { updated_at: string; draft: PrDraftBody };

/* kept on the server per PR, so a reload or a second device keeps them */
export type PrDraftList = {
  environment_id: string;
  repo: string;
  number: number;
  drafts: PrDraft[];
};

export function readPrDraftBody(value: unknown, path: string): PrDraftBody {
  const draft = readExact(value, path, [
    "kind",
    "thread_id",
    "text",
    "verdict",
    "head",
    "line_comments",
  ]);

  return {
    kind: draft.oneOf("kind", PR_DRAFT_KINDS),
    thread_id: draft.nullableStr("thread_id"),
    text: draft.str("text"),
    verdict: draft.nullableOneOf("verdict", PR_VERDICTS),
    head: draft.nullableStr("head"),
    line_comments: draft
      .list("line_comments")
      .map((item, index) => readPrLineComment(item, `${path}.line_comments[${index}]`)),
  };
}

export function readPrDraftList(value: unknown): PrDraftList {
  const list = readExact(value, "pr_drafts", ["environment_id", "repo", "number", "drafts"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    repo: list.str("repo"),
    number: list.uint("number"),
    drafts: list.list("drafts").map((item, index) => {
      const path = `pr_drafts.drafts[${index}]`;
      const draft = readExact(item, path, ["updated_at", "draft"]);

      return {
        updated_at: draft.str("updated_at"),
        draft: readPrDraftBody(draft.raw("draft"), `${path}.draft`),
      };
    }),
  };
}
