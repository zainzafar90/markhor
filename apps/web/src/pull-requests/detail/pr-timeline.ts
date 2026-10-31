import type {
  PrComment,
  PrConversation,
  PrReview,
  PrThread,
} from "../../contract/git/pull-request-conversation-contract.ts";

export type TimelineItem =
  | { kind: "comment"; comment: PrComment }
  | { kind: "review"; review: PrReview }
  | { kind: "thread"; thread: PrThread }
  | { kind: "bots"; comments: PrComment[] }
  | { kind: "resolved"; threads: PrThread[] };

type Dated = { at: number; item: TimelineItem };

function time(iso: string | undefined): number {
  const at = Date.parse(iso ?? "");

  return Number.isNaN(at) ? 0 : at;
}

function humanItems(conversation: PrConversation): Dated[] {
  const comments = conversation.comments
    .filter((comment) => !comment.bot)
    .map((comment): Dated => ({
      at: time(comment.created_at),
      item: { kind: "comment", comment },
    }));
  const reviews = conversation.reviews.map((review): Dated => ({
    at: time(review.submitted_at),
    item: { kind: "review", review },
  }));
  const threads = conversation.threads
    .filter((thread) => !thread.resolved)
    .map((thread): Dated => ({
      at: time(thread.comments[0]?.created_at),
      item: { kind: "thread", thread },
    }));

  return [...comments, ...reviews, ...threads];
}

function botRow(conversation: PrConversation): Dated[] {
  const comments = conversation.comments.filter((comment) => comment.bot);

  if (comments.length === 0) {
    return [];
  }

  const first = Math.min(...comments.map((comment) => time(comment.created_at)));

  return [{ at: first, item: { kind: "bots", comments } }];
}

export function buildTimeline(conversation: PrConversation): TimelineItem[] {
  const dated = [...humanItems(conversation), ...botRow(conversation)];
  const items = dated.toSorted((a, b) => a.at - b.at).map((each) => each.item);
  const resolved = conversation.threads.filter((thread) => thread.resolved);

  return resolved.length === 0 ? items : [...items, { kind: "resolved", threads: resolved }];
}
