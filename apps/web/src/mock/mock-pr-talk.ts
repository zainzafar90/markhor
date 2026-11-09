import type {
  PrComment,
  PrConversation,
  PrThread,
} from "../contract/git/pull-request-conversation-contract.ts";

const AT = "2026-10-26T08:30:00Z";

function comment(id: string, author: string, body: string, bot = false): PrComment {
  return {
    id,
    author,
    bot,
    body,
    body_cut: false,
    created_at: AT,
    url: null,
    can_edit: author === "zain",
    reactions: id === "c1" ? [{ content: "eyes", count: 2, mine: false }] : [],
  };
}

function thread(id: string, over: Partial<PrThread>): PrThread {
  const comments = [comment(`${id}-a`, "reviewer", "Why not close on blur?")];

  return {
    id,
    path: "src/share.ts",
    line: 2,
    start_line: null,
    side: "right",
    outdated: false,
    resolved: false,
    can_resolve: true,
    comments,
    comments_cut: { shown: comments.length, total: comments.length },
    ...over,
  };
}

const EMPTY_CUT = { shown: 0, total: 0 };

export function busyConversation(): PrConversation {
  const comments = [
    comment("c1", "reviewer", "Looks **close**. Can you add a test?"),
    comment("b1", "ci-bot", "Preview ready.", true),
    comment("b2", "ci-bot", "Coverage unchanged.", true),
  ];
  const threads = [
    thread("t-open", {}),
    thread("t-old", { outdated: true, line: 40 }),
    thread("t-done", { resolved: true, path: "src/header.tsx", line: 1 }),
  ];

  return {
    body_reactions: [{ content: "rocket", count: 1, mine: true }],
    comments,
    comments_cut: { shown: 3, total: 3 },
    reviews: [
      {
        id: "r1",
        author: "reviewer",
        bot: false,
        verdict: "changes_requested",
        body: "One question inline.",
        body_cut: false,
        submitted_at: AT,
        reactions: [],
      },
    ],
    reviews_cut: { shown: 1, total: 1 },
    threads,
    threads_cut: { shown: 3, total: 3 },
  };
}

export function quietConversation(): PrConversation {
  return {
    body_reactions: [],
    comments: [comment("c1", "zain", "Ready when you are.")],
    comments_cut: { shown: 1, total: 1 },
    reviews: [],
    reviews_cut: EMPTY_CUT,
    threads: [],
    threads_cut: EMPTY_CUT,
  };
}
