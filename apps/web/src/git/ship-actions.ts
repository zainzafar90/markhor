import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { publishLabel } from "./publish-copy.ts";

export type ShipActionId = "commit" | "push" | "pr" | "merge" | "publish";

/* reason is set exactly when the button is disabled */
export type ShipAction = {
  id: ShipActionId;
  label: string;
  reason: string | null;
};

export type ShipContext = { envLabel: string; online: boolean };

type Rule = (status: GitStatusReply, context: ShipContext) => string | null;

const COMMIT: Rule = (status) => {
  if (status.detached) {
    return "HEAD is detached; switch to a branch first.";
  }

  if (status.no_commits) {
    return "There is no commit yet to build on.";
  }

  return status.uncommitted === 0 ? "Nothing to commit." : null;
};

const PUSH: Rule = (status) => {
  if (status.detached) {
    return "HEAD is detached; switch to a branch first.";
  }

  if ((status.behind ?? 0) > 0) {
    return `Behind ${status.upstream ?? "the remote"}: pull or rebase first.`;
  }

  return status.upstream !== null && status.unpushed === 0 ? "Nothing to push." : null;
};

const PR: Rule = (status, context) => {
  if (status.detached) {
    return "HEAD is detached; switch to a branch first.";
  }

  if (status.pr_unavailable === "gh_missing") {
    return `gh is not installed on ${context.envLabel}.`;
  }

  if (status.pr_unavailable === "gh_logged_out") {
    return `gh is not signed in on ${context.envLabel}.`;
  }

  return status.upstream === null || (status.unpushed ?? 0) > 0 ? "Push the branch first." : null;
};

const PUBLISH: Rule = (status) => {
  if (status.detached) {
    return "HEAD is detached; switch to a branch first.";
  }

  if (status.uncommitted > 0 || (status.unpushed ?? 0) > 0) {
    return null;
  }

  return status.remote !== null && !hasOpenPr(status) ? null : "Nothing left to publish.";
};

const MERGE: Rule = (status) => {
  if (status.pr?.head == null) {
    return "The pull request has not been read from GitHub yet.";
  }

  return status.pr.state === "draft" ? "The pull request is a draft." : null;
};

function hasOpenPr(status: GitStatusReply): boolean {
  return status.pr !== null && status.pr.state !== "closed";
}

function offline(context: ShipContext): string | null {
  return context.online ? null : `${context.envLabel} is offline.`;
}

function action(
  id: ShipActionId,
  label: string,
  rule: Rule,
  status: GitStatusReply,
  context: ShipContext,
): ShipAction {
  return { id, label, reason: offline(context) ?? rule(status, context) };
}

/* the buttons that apply, each with its reason when off */
export function shipActions(status: GitStatusReply, context: ShipContext): ShipAction[] {
  if (status.remote === null) {
    return [
      action("commit", "Commit", COMMIT, status, context),
      action("publish", publishLabel(false), PUBLISH, status, context),
    ];
  }

  const actions = [
    action("commit", "Commit", COMMIT, status, context),
    action("push", "Push", PUSH, status, context),
  ];

  if (!hasOpenPr(status)) {
    actions.push(action("pr", "Open PR", PR, status, context));
  }

  if (hasOpenPr(status) && status.pr?.state !== "merged") {
    actions.push(action("merge", "Merge PR", MERGE, status, context));
  }

  actions.push(action("publish", publishLabel(true), PUBLISH, status, context));

  return actions;
}

export type BarFact = { key: string; text: string; tone: "plain" | "warn" };

/* what the bar shows beside the branch */
export function barFacts(status: GitStatusReply): BarFact[] {
  const facts: BarFact[] = [];

  if (status.detached) {
    facts.push({ key: "detached", text: "Detached HEAD", tone: "warn" });
  }

  if (status.no_commits) {
    facts.push({ key: "no-commits", text: "No commits yet", tone: "warn" });
  }

  if (status.uncommitted > 0) {
    facts.push({ key: "uncommitted", text: `${status.uncommitted} uncommitted`, tone: "plain" });
  }

  if ((status.unpushed ?? 0) > 0) {
    facts.push({ key: "unpushed", text: `${status.unpushed} unpushed`, tone: "plain" });
  }

  if (status.upstream !== null && (status.ahead !== null || status.behind !== null)) {
    const text = `↑${status.ahead ?? 0} ↓${status.behind ?? 0}`;

    facts.push({ key: "sync", text, tone: (status.behind ?? 0) > 0 ? "warn" : "plain" });
  }

  return facts;
}

export function prChip(status: GitStatusReply): { text: string; tone: "plain" | "warn" } | null {
  const { pr } = status;

  if (pr === null) {
    return null;
  }

  const parts = [`PR #${pr.number}`];

  if (pr.state !== null) {
    parts.push(pr.state);
  }

  if (pr.checks !== null && pr.checks !== "none") {
    parts.push(`checks ${pr.checks}`);
  }

  return { text: parts.join(" · "), tone: pr.checks === "failing" ? "warn" : "plain" };
}

export type HeaderShip = { commit: boolean; push: boolean };

/* the header offers only what there is to do */
export function headerShip(status: GitStatusReply): HeaderShip {
  const unpushed = (status.unpushed ?? 0) > 0;
  const unpublished = status.upstream === null && (status.ahead ?? 0) > 0;

  return {
    commit: status.uncommitted > 0,
    push: status.remote !== null && (unpushed || unpublished),
  };
}

/* "3 min ago" for a bar drawn from old data */
export function ageLabel(updatedAt: number, now: number): string {
  const seconds = Math.max(0, Math.round((now - updatedAt) / 1000));

  if (seconds < 45) {
    return "just now";
  }

  const minutes = Math.round(seconds / 60);

  return minutes < 60 ? `${minutes} min ago` : `${Math.round(minutes / 60)} h ago`;
}
