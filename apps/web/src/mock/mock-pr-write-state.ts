import type { PrState } from "../contract/git/git-status-contract.ts";
import type {
  PrComment,
  PrConversation,
  PrReview,
  PrThread,
} from "../contract/git/pull-request-conversation-contract.ts";
import type { PrDraft } from "../contract/git/pull-request-draft-contract.ts";
import type { PrReactionCount } from "../contract/git/pull-request-conversation-contract.ts";
import type { PrReaction, PrReactionSubject } from "../contract/git/pull-request-write-contract.ts";
import { subjectKey, withReaction } from "../pull-requests/reaction/pr-reaction-model.ts";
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
  /* applied in order */
  labelEdits: { add: string[]; remove: string[] }[];
  reviewerEdits: { logins: string[]; teams: string[]; on: boolean }[];
  /* reactions set, in order, per subject */
  reactions: Map<string, [PrReaction, boolean][]>;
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
    labelEdits: [],
    reviewerEdits: [],
    reactions: new Map(),
  };

  all.set(number, fresh);

  return fresh;
}

function reactedOf(
  subject: PrReactionSubject,
  base: readonly PrReactionCount[],
  overlay: PrOverlay,
): PrReactionCount[] {
  const set = overlay.reactions.get(subjectKey(subject)) ?? [];

  return set.reduce((all, [content, on]) => withReaction(all, content, on), [...base]);
}

function editedOf(comment: PrComment, overlay: PrOverlay): PrComment {
  const body = overlay.edits.get(comment.id) ?? comment.body;
  const reactions = reactedOf({ kind: "comment", id: comment.id }, comment.reactions, overlay);

  return { ...comment, body, reactions };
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
  const reviews = [...base.reviews, ...overlay.reviews].map((review) => ({
    ...review,
    reactions: reactedOf({ kind: "review", id: review.id }, review.reactions, overlay),
  }));

  return {
    body_reactions: reactedOf({ kind: "body" }, base.body_reactions, overlay),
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
      labels: overlay.labelEdits.reduce(
        (all, edit) => [...all.filter((name) => !edit.remove.includes(name)), ...edit.add],
        header.labels,
      ),
      reviewers: overlay.reviewerEdits.reduce(
        (all, edit) => [
          ...all.filter((login) => !edit.logins.includes(login)),
          ...(edit.on ? edit.logins : []),
        ],
        header.reviewers,
      ),
      review_teams: overlay.reviewerEdits.reduce(
        (all, edit) =>
          all.filter(
            (team) => edit.on || !edit.teams.some((slug) => team.slug.endsWith(`/${slug}`)),
          ),
        header.review_teams,
      ),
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
