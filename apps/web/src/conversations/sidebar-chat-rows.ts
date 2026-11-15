import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import type { WorktreeState, WorktreeStatus } from "../contract/git/worktree-contract.ts";
import type { EnvStatus } from "../environments/environment-status.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import { backgroundOf, runningOf } from "../background/background-tasks-state.ts";
import { acpKey, HARNESS_LABEL, optionLabel } from "../harness/harness-choice.ts";
import { askFromSummary, type ChatAsk } from "../status/chat-ask.ts";
import type { RunOutcome } from "../status/chat-status.ts";
import { isSnoozed, isUnread } from "./chat-marks.ts";
import type { SidebarRow } from "./sidebar-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

/* projects and chats are null until first loaded */
export type EnvSnapshot = {
  key: string;
  label: string;
  status: EnvStatus;
  projects: readonly Project[] | null;
  moreProjects: boolean;
  chats: readonly ConversationSummary[] | null;
  worktrees: ReadonlyMap<string, WorktreeStatus>;
};

/* null: not a worktree; unknown: not loaded */
export type WorktreeMark = WorktreeState | "unknown" | null;

export type ChatRow = SidebarRow & {
  envKey: string;
  projectId: string | null;
  projectName: string | null;
  worktree: WorktreeMark;
  branch: string | null;
  pr: number | null;
  /* absent: no PR on a live worktree */
  openPr?: true;
  /* null while the chat is being created */
  harness: Harness | null;
  /* acp chats only */
  acpAgent?: string;
  pinned: boolean;
  /* kept on the Deck on every device */
  keep?: boolean;
  snoozed: boolean;
  returnAt?: string | null;
  outputSeq?: number;
  /* parent chat whose agent started this; absent: person */
  startedBy?: string;
  /* how the last run ended */
  outcome?: RunOutcome;
  /* set when the run did not complete */
  failReason?: string;
  /* absent: nothing pending */
  ask?: ChatAsk;
  /* absent: no background tasks */
  backgroundTasks?: number;
};

function outcomeFields(item: ConversationSummary): Pick<ChatRow, "outcome" | "failReason"> {
  const last = item.last_run_outcome;

  if (last === undefined) {
    return {};
  }

  return {
    outcome: last.status,
    ...(last.reason === undefined ? {} : { failReason: last.reason }),
  };
}

function backgroundFields(item: ConversationSummary): Pick<ChatRow, "backgroundTasks"> {
  const { total } = runningOf(backgroundOf(item));

  return total === 0 ? {} : { backgroundTasks: total };
}

function askFields(item: ConversationSummary): Pick<ChatRow, "ask"> {
  return item.pending_ask === undefined ? {} : { ask: askFromSummary(item.pending_ask) };
}

export function summaryRows(env: EnvSnapshot, now: number): ChatRow[] {
  const names = new Map((env.projects ?? []).map((item) => [item.project_id, item.name]));

  return (env.chats ?? []).map((item): ChatRow => {
    const worktree = item.worktree_id === null ? null : env.worktrees.get(item.worktree_id);

    return {
      id: item.conversation_id,
      title: item.title,
      status: item.status,
      attention: item.attention,
      lastActivityAt: item.last_activity_at,
      known: true,
      unread: isUnread(item),
      outputSeq: item.output_seq,
      envKey: env.key,
      projectId: item.project_id,
      projectName: item.project_id === null ? null : (names.get(item.project_id) ?? null),
      worktree: worktree === undefined ? "unknown" : (worktree?.state ?? null),
      branch: worktree?.branch ?? null,
      pr: worktree?.pr_number ?? null,
      harness: item.harness,
      ...(item.acp_agent === undefined ? {} : { acpAgent: item.acp_agent }),
      pinned: item.marks.pinned,
      ...(item.marks.keep_on_deck === true ? { keep: true } : {}),
      ...(item.open_pr === true ? { openPr: true } : {}),
      snoozed: isSnoozed(item.marks, item.output_seq, now),
      returnAt: item.marks.snooze?.until ?? null,
      ...(item.started_by === undefined ? {} : { startedBy: item.started_by }),
      ...outcomeFields(item),
      ...askFields(item),
      ...backgroundFields(item),
    };
  });
}

export function pendingRows(
  envs: readonly EnvSnapshot[],
  pending: ReadonlyMap<string, CreationState>,
): ChatRow[] {
  const known = new Set(
    envs.flatMap((env) => (env.chats ?? []).map((chat) => chat.conversation_id)),
  );

  return [...pending]
    .filter(([id]) => !known.has(id))
    .map(([id, state]) => ({
      id,
      title: "New chat",
      status: state.kind,
      attention: null,
      lastActivityAt: null,
      known: false,
      unread: false,
      envKey: state.envKey,
      projectId: state.projectId,
      projectName: null,
      worktree: null,
      branch: null,
      pr: null,
      harness: null,
      pinned: false,
      snoozed: false,
    }));
}

const GENERATED_BRANCH = /\/[0-9a-f]{8,}$/;

/* a generated worktree name tells nobody anything */
function readableBranch(branch: string | null): string | null {
  return branch !== null && GENERATED_BRANCH.test(branch) ? null : branch;
}

function agentText(row: ChatRow, acpAgents: readonly AcpAgent[]): string | null {
  if (row.harness === null) {
    return null;
  }

  return row.acpAgent === undefined
    ? HARNESS_LABEL[row.harness]
    : optionLabel(acpKey(row.acpAgent), acpAgents);
}

/* project only outside its group; long branches last */
export function rowMeta(
  row: ChatRow,
  showProject: boolean,
  acpAgents: readonly AcpAgent[] = [],
): string[] {
  const place = row.pr === null ? readableBranch(row.branch) : `#${row.pr}`;
  const parts = [showProject ? row.projectName : null, agentText(row, acpAgents), place];

  return parts.filter((part) => part !== null);
}
