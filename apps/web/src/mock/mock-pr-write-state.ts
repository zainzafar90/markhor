import type { PrState } from "../contract/git/git-status-contract.ts";
import type {
  PrComment,
  PrConversation,
  PrReview,
  PrThread,
} from "../contract/git/pull-request-conversation-contract.ts";
import type { PrDraft } from "../contract/git/pull-request-draft-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import type { Scene } from "./mock-pr-scenes.ts";

export type PrOverlay = {
  comments: PrComment[];
  replies: Map<string, PrComment[]>;
  resolved: Map<string, boolean>;
  reviews: PrReview[];
  threads: PrThread[];
  title: string | null;
  body: string | null;
  state: PrState | null;
  rerun: boolean;
  drafts: PrDraft[];
  /* comment id to its new body */
  edits: Map<string, string>;
  autoMerge: boolean;
};

const overlays = new WeakMap<MockJournal, Map<number, PrOverlay>>();

export function overlayOf(journal: MockJournal, number: number): PrOverlay {
  const all = overlays.get(journal) ?? new Map<number, PrOverlay>();
  const found = all.get(number);

  overlays.set(journal, all);

  if (found) {
    return found;
  }

  const fresh: PrOverlay = {
    comments: [],
    replies: new Map(),
    resolved: new Map(),
    reviews: [],
    threads: [],
    title: null,
    body: null,
    state: null,
    rerun: false,
    drafts: [],
    edits: new Map(),
    autoMerge: false,
  };

  all.set(number, fresh);

  return fresh;
}

function editedOf(comment: PrComment, overlay: PrOverlay): PrComment {
  const body = overlay.edits.get(comment.id);

  return body === undefined ? comment : { ...comment, body };
}

function threadOf(thread: PrThread, overlay: PrOverlay): PrThread {
  const added = overlay.replies.get(thread.id) ?? [];
  const comments = [...thread.comments, ...added].map((comment) => editedOf(comment, overlay));

  return {
    ...thread,
    resolved: overlay.resolved.get(thread.id) ?? thread.resolved,
    comments,
    comments_cut: { shown: comments.length, total: comments.length },
  };
}

function conversationOf(base: PrConversation, overlay: PrOverlay): PrConversation {
  const comments = [...base.comments, ...overlay.comments].map((comment) =>
    editedOf(comment, overlay),
  );
  const reviews = [...base.reviews, ...overlay.reviews];

  return {
    comments,
    comments_cut: { shown: comments.length, total: comments.length },
    reviews,
    reviews_cut: { shown: reviews.length, total: reviews.length },
    threads: [...base.threads, ...overlay.threads].map((thread) => threadOf(thread, overlay)),
    threads_cut: {
      shown: base.threads.length + overlay.threads.length,
      total: base.threads_cut.total + overlay.threads.length,
    },
  };
}

export function applyOverlay(journal: MockJournal, number: number, scene: Scene): Scene {
  const overlay = overlayOf(journal, number);
  const { header } = scene;

  return {
    header: {
      ...header,
      title: overlay.title ?? header.title,
      body: overlay.body ?? header.body,
      state: overlay.state ?? header.state,
      auto_merge: overlay.autoMerge || header.auto_merge,
    },
    checks: overlay.rerun
      ? {
          ...scene.checks,
          summary: "pending",
          checks: scene.checks.checks.map((check) =>
            check.state === "failing" ? { ...check, state: "pending", duration_ms: null } : check,
          ),
        }
      : scene.checks,
    conversation:
      scene.conversation.state === "ready"
        ? { state: "ready", data: conversationOf(scene.conversation.data, overlay) }
        : scene.conversation,
  };
}
