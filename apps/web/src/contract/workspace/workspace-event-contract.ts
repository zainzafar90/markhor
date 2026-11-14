import { readExact, readOptionalFlag, readUuid } from "../contract-reader.ts";
import { readGitProgress, type GitProgress } from "../git/git-action-contract.ts";
import { readFolderChanged, type FolderChanged } from "../git/worktree-edit-contract.ts";
import { readProjectFacts, type ProjectFacts } from "./project-contract.ts";
import {
  WORKTREE_STATES,
  readWorktreeFacts,
  type WorktreeFacts,
  type WorktreeState,
} from "../git/worktree-contract.ts";

type WorktreePublished = {
  worktree_id: string;
  commit: string;
  pr_url: string | null;
  pr_number: number | null;
};

type ProjectAgentToolsChanged = {
  project_id: string;
  enabled: boolean;
  show: boolean;
  own_mcp: boolean;
  device: string;
};

/* project.* events carry a null conversation_id */
export type WorkspaceEventBody =
  | { type: "conversation.archived" | "conversation.unarchived"; data: Record<string, never> }
  | { type: "project.created" | "project.updated"; data: ProjectFacts }
  | { type: "project.removed"; data: { project_id: string } }
  | { type: "project.agent_tools_changed"; data: ProjectAgentToolsChanged }
  | { type: "worktree.created"; data: WorktreeFacts }
  | { type: "worktree.state_changed"; data: { worktree_id: string; state: WorktreeState } }
  | { type: "worktree.published"; data: WorktreePublished }
  | { type: "conversation.folder_changed"; data: FolderChanged }
  | { type: "git.progress"; data: GitProgress };

const WORKSPACE_EVENT_TYPES = [
  "conversation.archived",
  "conversation.unarchived",
  "project.created",
  "project.updated",
  "project.removed",
  "project.agent_tools_changed",
  "worktree.created",
  "worktree.state_changed",
  "worktree.published",
  "conversation.folder_changed",
  "git.progress",
] as const satisfies readonly WorkspaceEventBody["type"][];

export function workspaceEventType(type: string): WorkspaceEventBody["type"] | undefined {
  return WORKSPACE_EVENT_TYPES.find((candidate) => candidate === type);
}

function readPublished(value: unknown, path: string): WorktreePublished {
  const data = readExact(value, path, ["worktree_id", "commit", "pr_url", "pr_number"]);

  return {
    worktree_id: readUuid(data, "worktree_id"),
    commit: data.str("commit"),
    pr_url: data.nullableStr("pr_url"),
    pr_number: data.nullableUint("pr_number"),
  };
}

export function readWorkspaceEvent(
  type: WorkspaceEventBody["type"],
  value: unknown,
  path: string,
): WorkspaceEventBody {
  switch (type) {
    case "conversation.archived":
    case "conversation.unarchived": {
      readExact(value, path, []);
      return { type, data: {} };
    }
    case "project.created":
    case "project.updated": {
      return { type, data: readProjectFacts(value, path) };
    }
    case "project.removed": {
      return {
        type,
        data: { project_id: readUuid(readExact(value, path, ["project_id"]), "project_id") },
      };
    }
    case "project.agent_tools_changed": {
      const data = readExact(value, path, ["project_id", "enabled", "device"], ["show", "own_mcp"]);

      return {
        type,
        data: {
          project_id: readUuid(data, "project_id"),
          enabled: data.bool("enabled"),
          show: readOptionalFlag(data, "show"),
          own_mcp: readOptionalFlag(data, "own_mcp"),
          device: data.str("device"),
        },
      };
    }
    case "worktree.created": {
      return { type, data: readWorktreeFacts(value, path) };
    }
    case "worktree.state_changed": {
      const data = readExact(value, path, ["worktree_id", "state"]);
      return {
        type,
        data: {
          worktree_id: readUuid(data, "worktree_id"),
          state: data.oneOf("state", WORKTREE_STATES),
        },
      };
    }
    case "worktree.published": {
      return { type, data: readPublished(value, path) };
    }
    case "conversation.folder_changed": {
      return { type, data: readFolderChanged(value, path) };
    }
    case "git.progress": {
      return { type, data: readGitProgress(value, path) };
    }
  }
}
