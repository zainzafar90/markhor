import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import {
  agentCommandsKey,
  archivedKey,
  bookmarksKey,
  chatUsageKey,
  conversationsKey,
  diffKey,
  envRootKey,
  familyKey,
  handoffKey,
  rewindStateKey,
  timelineKey,
  timelineTurnsKey,
  turnDiffsKey,
  warmChatsKey,
} from "./env-query-keys.ts";
import { resumeOfferKey } from "../schedule/schedule-queries.ts";

/* git work runs only when something git-related moved */
const GIT_EVENTS = new Set<MarkhorEvent["type"]>([
  "run.ended",
  "conversation.archived",
  "conversation.unarchived",
  "worktree.created",
  "worktree.state_changed",
  "worktree.published",
  "conversation.folder_changed",
  "git.progress",
]);

/* these events leave the chat list alone */
const LIST_KEPT_EVENTS = new Set<MarkhorEvent["type"]>([
  "checkpoint.captured",
  "file.saved",
  "mcp.tool_called",
  "project.agent_tools_changed",
  "git.progress",
  "pr.updated",
  "message.bookmarked",
  "run.native_turn",
  "run.commands_changed",
  "schedule.changed",
  "accounts.changed",
]);

/* dispatch_unknown runs never emit run.ended */
const CHAT_USAGE_EVENTS = new Set<MarkhorEvent["type"]>([
  "run.started",
  "run.dispatch_unknown",
  "run.context",
  "run.mcp_server",
  "run.compacted",
  "run.ended",
]);

/* folded turns leave the minimap and its bookmarks */
const REWIND_EVENTS = new Set<MarkhorEvent["type"]>([
  "conversation.rewound",
  "conversation.rewind_undone",
]);

const HANDOFF_EVENTS = new Set<MarkhorEvent["type"]>([
  "conversation.agent_switched",
  "run.handoff",
]);

/* history moves; the archive gains the source */
const TRANSFER_EVENTS = new Set<MarkhorEvent["type"]>([
  "conversation.moved_in",
  "conversation.blocks_moved",
  "conversation.moved_out",
]);

/* a turn parks or takes a warm agent */
const WARM_EVENTS = new Set<MarkhorEvent["type"]>([
  "run.started",
  "run.ended",
  "conversation.archived",
  "conversation.settings_changed",
]);

/* includes data the archive view shows */
function gitKeys(envKey: string): (readonly unknown[])[] {
  return [
    familyKey(envKey, "worktrees"),
    familyKey(envKey, "diff"),
    familyKey(envKey, "git-status"),
    archivedKey(envKey),
  ];
}

/* after a git action: also rereads slow data */
export function gitActionStaleKeys(envKey: string): (readonly unknown[])[] {
  return [...gitKeys(envKey), familyKey(envKey, "git-refresh")];
}

export function staleKeys(envKey: string, event: MarkhorEvent | null): (readonly unknown[])[] {
  if (event === null) {
    return [envRootKey(envKey)];
  }

  const keys: (readonly unknown[])[] = LIST_KEPT_EVENTS.has(event.type)
    ? []
    : [conversationsKey(envKey)];

  if (event.type.startsWith("project.") || event.type === "conversation.created") {
    keys.push(familyKey(envKey, "projects"));
  }

  if (GIT_EVENTS.has(event.type)) {
    keys.push(...gitKeys(envKey));
  }

  if (event.type === "run.ended") {
    keys.push(familyKey(envKey, "files"), familyKey(envKey, "file"));

    if (event.conversation_id !== null) {
      keys.push(turnDiffsKey(envKey, event.conversation_id));
    }
  }

  if (event.type === "run.commands_changed" && event.conversation_id !== null) {
    keys.push(agentCommandsKey(envKey, event.conversation_id));
  }

  if (event.type === "schedule.changed") {
    keys.push(familyKey(envKey, "schedule"), familyKey(envKey, "schedule-resume"));
  }

  /* another device armed or cleared auto-resume */
  if (event.type === "conversation.marked" && event.conversation_id !== null) {
    keys.push(resumeOfferKey(envKey, event.conversation_id));
  }

  /* probes finished on a request another client made */
  if (event.type === "accounts.changed") {
    keys.push(familyKey(envKey, "accounts"));
  }

  /* saves on any device refresh readers */
  if (event.type === "file.saved") {
    keys.push(familyKey(envKey, "file"), ...gitKeys(envKey));
  }

  if (WARM_EVENTS.has(event.type)) {
    keys.push(warmChatsKey(envKey));
  }

  if (event.type === "message.bookmarked" && event.conversation_id !== null) {
    keys.push(
      timelineTurnsKey(envKey, event.conversation_id),
      bookmarksKey(envKey, event.conversation_id),
    );
  }

  if (REWIND_EVENTS.has(event.type) && event.conversation_id !== null) {
    keys.push(
      bookmarksKey(envKey, event.conversation_id),
      rewindStateKey(envKey, event.conversation_id),
      turnDiffsKey(envKey, event.conversation_id),
      diffKey(envKey, event.conversation_id),
      timelineKey(envKey, event.conversation_id),
    );
  }

  if (HANDOFF_EVENTS.has(event.type) && event.conversation_id !== null) {
    keys.push(handoffKey(envKey, event.conversation_id));
  }

  if (TRANSFER_EVENTS.has(event.type) && event.conversation_id !== null) {
    keys.push(
      archivedKey(envKey),
      bookmarksKey(envKey, event.conversation_id),
      handoffKey(envKey, event.conversation_id),
      timelineKey(envKey, event.conversation_id),
    );
  }

  /* a started turn seals the undo */
  if (event.type === "run.started" && event.conversation_id !== null) {
    keys.push(rewindStateKey(envKey, event.conversation_id));
  }

  if (event.type === "checkpoint.captured" && event.conversation_id !== null) {
    keys.push(turnDiffsKey(envKey, event.conversation_id));
  }

  if (CHAT_USAGE_EVENTS.has(event.type) && event.conversation_id !== null) {
    keys.push(chatUsageKey(envKey, event.conversation_id));
  }

  return keys;
}

/* root switch must drop old text */
export function resetKeys(envKey: string, event: MarkhorEvent | null): (readonly unknown[])[] {
  if (event?.type !== "conversation.folder_changed" || event.conversation_id === null) {
    return [];
  }

  return [
    [...familyKey(envKey, "file"), event.conversation_id],
    [...familyKey(envKey, "file-image"), event.conversation_id],
  ];
}
