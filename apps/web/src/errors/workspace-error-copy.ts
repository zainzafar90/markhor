import { describeError, upperFirst } from "../api/failure-text.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";

export type Failure = Exclude<ApiResult<unknown>, { kind: "ok" }>;

export type CopyContext = { envLabel: string; baseBranch?: string | null };

type Copy = (message: string, context: CopyContext) => string;

const COPY: Partial<Record<ErrorCode, Copy>> = {
  invalid: (message) => `That wasn't accepted: ${message}.`,
  unauthorized: (_, { envLabel }) =>
    `${envLabel} didn't accept this browser's token. Pair it again.`,
  not_found: (_, { envLabel }) => `Not found on ${envLabel}; it may have been removed.`,
  unsupported: (message, { envLabel }) => `${envLabel} can't do that: ${message}.`,
  rate_limited: () => "Too many requests at once. Wait a moment, then try again.",
  path_outside_home: (_, { envLabel }) => `That folder is outside the home folder on ${envLabel}.`,
  path_not_found: (_, { envLabel }) => `That folder doesn't exist on ${envLabel}.`,
  path_exists: () => "A folder with that name is already in the projects folder.",
  not_a_git_repo: () => "This folder isn't a git repository, so there's no diff or PR.",
  project_id_conflict: () => "That clashed with an earlier request. Close this and try again.",
  group_id_conflict: () => "That compare send clashed with an earlier one. Start it again.",
  project_exists: () => "That folder is already a project.",
  project_not_empty: () => "Archive the project's chats and remove its worktrees first.",
  run_active: () => "A run is going in this chat. Try again when it ends.",
  no_changes: (_, { baseBranch }) =>
    `Nothing to commit, and nothing ahead of ${baseBranch ?? "the base branch"}.`,
  push_rejected: () =>
    "The push was rejected: the remote branch has commits this one lacks. Ask the agent to pull or rebase, then try again.",
  gh_missing: (_, { envLabel }) =>
    `The GitHub CLI (gh) isn't installed on ${envLabel}. Install it there, then try again.`,
  gh_logged_out: (_, { envLabel }) =>
    `The GitHub CLI isn't logged in on ${envLabel}. Run gh auth login there, then try again.`,
  git_failed: (message) => `Git failed: ${message}`,
  git_timeout: () => "Git took too long, so the outcome is unknown. Trying again is safe.",
  git_auth_failed: (_, { envLabel }) =>
    `Git was refused for credentials on ${envLabel}. Sign in there (a credential helper, SSH key or gh auth login), then try again.`,
  hook_failed: () => "A git hook stopped this. Its output is below; fix that, then try again.",
  git_identity_missing: (_, { envLabel }) =>
    `Git has no user name or email on ${envLabel}. Set user.name and user.email there, then try again.`,
  detached_head: () => "HEAD is detached. Switch to a branch first.",
  behind_upstream: () => "The remote has commits this branch lacks. Pull or rebase first.",
  pr_not_found: () =>
    "That pull request isn't this branch's pull request any more. Refresh, then look again.",
  pr_head_moved: () =>
    "The pull request has new commits since you looked. Refresh and check it again.",
  gh_rate_limited: (_, { envLabel }) =>
    `GitHub is rate limiting ${envLabel}. Try again after the reset time.`,
  gh_timeout: () =>
    "GitHub took too long, so the outcome is unknown. Check the PR before trying again.",
  file_conflict: () =>
    "The file changed on disk since you opened it. Compare, reload or overwrite.",
  confirm_required: (message) => message,
  owner_only: () => "Only an owner device can do that.",
  checkpoint_unavailable: (message) => message,
  git_busy: () => "Another git action is still running in this folder. Try again in a moment.",
  peer_unreachable: (_, { envLabel }) => `${envLabel} is offline or asleep. Nothing was sent.`,
  peer_rejected: (_, { envLabel }) =>
    `${envLabel} refused the hub's token. Mint a new one there with markhor device add --hub.`,
  peer_no_reply: (_, { envLabel }) =>
    `${envLabel} didn't answer in time, so the outcome is unknown. Trying again is safe.`,
};

export type LostReply = Extract<Failure, { kind: "unknown" }>;

/* the lead for a reply that never came or made no sense */
export function lostReplyLead(failure: LostReply, envLabel: string): string {
  return failure.unreadable
    ? `${upperFirst(envLabel)} sent a reply this app couldn't read`
    : `No reply from ${envLabel}`;
}

/* plain words for a typed refusal or a lost reply */
export function workspaceErrorCopy(failure: Failure, context: CopyContext): string {
  if (failure.kind === "unknown") {
    return `${lostReplyLead(failure, context.envLabel)}. It may have gone through; check before trying again.`;
  }

  const copy = COPY[failure.error.error];

  return upperFirst(copy ? copy(failure.error.message, context) : describeError(failure.error));
}

/* generic refusals; their server text names no detail to act on */
const GENERIC: ReadonlySet<ErrorCode> = new Set(["unauthorized", "rate_limited", "owner_only"]);

/* for calls whose server messages are written for the person using the app */
export function serverTextCopy(failure: Failure, context: CopyContext): string {
  if (failure.kind === "rejected" && !GENERIC.has(failure.error.error)) {
    return describeError(failure.error);
  }

  return workspaceErrorCopy(failure, context);
}
