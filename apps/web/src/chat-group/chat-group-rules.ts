import type { PermissionMode } from "../contract/agent/agent-controls-contract.ts";
import {
  MAX_GROUP_TARGETS,
  MIN_GROUP_TARGETS,
  type GroupPlacement,
} from "../contract/conversation/chat-group-request-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { AGENT_SUPPORT } from "../controls/agent-controls.ts";
import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { ChatGroupTarget } from "./chat-group-target.ts";
import type { OpenSeat } from "./chat-group-targets.ts";

export const IN_FOLDER_BLOCKED =
  "Several agents can't write one folder at once; pick a git project";

type ChatGroupPlace = { projectId: string | null; worktree: boolean };

export type ChatGroupCheck =
  | { kind: "ok"; placement: GroupPlacement }
  | { kind: "blocked"; message: string; because: string | null };

function canAsk(harness: Harness): boolean {
  return AGENT_SUPPORT[harness].modes.includes("ask");
}

/* worktrees keep own start mode; shared folder asks */
export function permissionFor(harness: Harness, placement: GroupPlacement): PermissionMode | null {
  return placement === "in_folder" && canAsk(harness) ? "ask" : null;
}

function countProblem(count: number): string | null {
  if (count < MIN_GROUP_TARGETS) {
    return `Pick at least ${MIN_GROUP_TARGETS} agents to compare.`;
  }

  return count > MAX_GROUP_TARGETS ? `Compare at most ${MAX_GROUP_TARGETS} agents.` : null;
}

export function checkChatGroup(
  targets: readonly ChatGroupTarget[],
  place: ChatGroupPlace,
): ChatGroupCheck {
  const problem = countProblem(targets.length);

  if (problem !== null) {
    return { kind: "blocked", message: problem, because: null };
  }

  if (place.worktree && place.projectId !== null) {
    return { kind: "ok", placement: "worktree" };
  }

  const stuck = targets.find((target) => !canAsk(target.harness));

  if (stuck) {
    return {
      kind: "blocked",
      message: IN_FOLDER_BLOCKED,
      because: `${HARNESS_LABEL[stuck.harness]} has no Ask mode.`,
    };
  }

  return { kind: "ok", placement: "in_folder" };
}

const FILES_NEED_OPEN = "Files stay with this chat. Include it in the compare to send them.";

/* the server shares files from the open chat only */
export function openSeatRefusal(open: OpenSeat, attachments: number): string | null {
  return open === "out" && attachments > 0 ? FILES_NEED_OPEN : null;
}
