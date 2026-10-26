import { readExact } from "./contract-reader.ts";
import { readCut, type PrCut } from "./pull-request-facts-contract.ts";

export type PrComment = {
  id: string;
  author: string;
  bot: boolean;
  body: string;
  created_at: string;
  url: string | null;
};

export const PR_REVIEW_VERDICTS = [
  "approved",
  "changes_requested",
  "commented",
  "dismissed",
] as const;

export type PrReviewVerdict = (typeof PR_REVIEW_VERDICTS)[number];

export type PrReview = {
  id: string;
  author: string;
  bot: boolean;
  verdict: PrReviewVerdict;
  body: string;
  submitted_at: string;
};

export const PR_SIDES = ["left", "right"] as const;

/* the side of the diff a line comment sits on */
export type PrSide = (typeof PR_SIDES)[number];

/* line is null when the line no longer exists; outdated says so */
export type PrThread = {
  id: string;
  path: string;
  line: number | null;
  start_line: number | null;
  side: PrSide;
  outdated: boolean;
  resolved: boolean;
  can_resolve: boolean;
  comments: PrComment[];
};

/* top-level comments, reviews and review threads, each with its own cut */
export type PrConversation = {
  comments: PrComment[];
  comments_cut: PrCut;
  reviews: PrReview[];
  threads: PrThread[];
  threads_cut: PrCut;
};

function readComment(value: unknown, path: string): PrComment {
  const comment = readExact(value, path, ["id", "author", "bot", "body", "created_at", "url"]);

  return {
    id: comment.str("id"),
    author: comment.str("author"),
    bot: comment.bool("bot"),
    body: comment.str("body"),
    created_at: comment.str("created_at"),
    url: comment.nullableStr("url"),
  };
}

function readReview(value: unknown, path: string): PrReview {
  const review = readExact(value, path, ["id", "author", "bot", "verdict", "body", "submitted_at"]);

  return {
    id: review.str("id"),
    author: review.str("author"),
    bot: review.bool("bot"),
    verdict: review.oneOf("verdict", PR_REVIEW_VERDICTS),
    body: review.str("body"),
    submitted_at: review.str("submitted_at"),
  };
}

function readThread(value: unknown, path: string): PrThread {
  const thread = readExact(value, path, [
    "id",
    "path",
    "line",
    "start_line",
    "side",
    "outdated",
    "resolved",
    "can_resolve",
    "comments",
  ]);

  return {
    id: thread.str("id"),
    path: thread.str("path"),
    line: thread.nullableUint("line"),
    start_line: thread.nullableUint("start_line"),
    side: thread.oneOf("side", PR_SIDES),
    outdated: thread.bool("outdated"),
    resolved: thread.bool("resolved"),
    can_resolve: thread.bool("can_resolve"),
    comments: thread
      .list("comments")
      .map((comment, index) => readComment(comment, `${path}.comments[${index}]`)),
  };
}

export function readPrConversation(value: unknown, path: string): PrConversation {
  const conversation = readExact(value, path, [
    "comments",
    "comments_cut",
    "reviews",
    "threads",
    "threads_cut",
  ]);

  return {
    comments: conversation
      .list("comments")
      .map((comment, index) => readComment(comment, `${path}.comments[${index}]`)),
    comments_cut: readCut(conversation.raw("comments_cut"), `${path}.comments_cut`),
    reviews: conversation
      .list("reviews")
      .map((review, index) => readReview(review, `${path}.reviews[${index}]`)),
    threads: conversation
      .list("threads")
      .map((thread, index) => readThread(thread, `${path}.threads[${index}]`)),
    threads_cut: readCut(conversation.raw("threads_cut"), `${path}.threads_cut`),
  };
}
