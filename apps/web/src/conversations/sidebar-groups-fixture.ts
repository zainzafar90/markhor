import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { Project } from "../contract/workspace/project-contract.ts";
import { nativeControls } from "../controls/agent-controls.ts";
import type { EnvSnapshot } from "./sidebar-chat-rows.ts";
import { SETTLED_AFTER_MS } from "./sidebar-rows.ts";
import type { CreationState } from "./use-conversation-creator.ts";

export const NOW = Date.parse("2026-10-24T12:00:00Z");
export const ago = (ms: number): string => new Date(NOW - ms).toISOString();
export const OLD = ago(SETTLED_AFTER_MS + 1);

export function project(id: string, lastActive: string): Project {
  return {
    project_id: `00000000-0000-7000-8000-00000000000${id}`,
    name: `p${id}`,
    path: `/home/z/p${id}`,
    default_harness: "claude",
    references: [],
    created_at: lastActive,
    last_active_at: lastActive,
  };
}

export function chat(id: string, projectId: string | null, at: string): ConversationSummary {
  return {
    conversation_id: id,
    title: id,
    status: "idle",
    last_activity_at: at,
    queue_paused_reason: null,
    harness: "claude",
    default_model: "default",
    settings_revision: 0,
    ...nativeControls("claude"),
    attention: null,
    project_id: projectId,
    worktree_id: null,
    archived: false,
    output_seq: 0,
    marks: { seen_seq: 0, pinned: false, snooze: null },
  };
}

export function env(partial: Partial<EnvSnapshot>): EnvSnapshot {
  return {
    key: "vps",
    label: "vps",
    status: "online",
    projects: [],
    moreProjects: false,
    chats: [],
    worktrees: new Map(),
    ...partial,
  };
}

export const NONE = new Map<string, CreationState>();
export const OPEN = { collapsed: new Set<string>(), settledOpen: new Set<string>() };
