import type { ZenroEvent } from "../contract/event-contract.ts";
import {
  archivedKey,
  bookmarksKey,
  chatUsageKey,
  conversationsKey,
  diffKey,
  envRootKey,
  rewindStateKey,
  timelineKey,
  timelineTurnsKey,
  turnDiffsKey,
  turnPatchesKey,
  warmChatsKey,
} from "./env-query-keys.ts";

/* git work runs only when something git-related moved */
const GIT_EVENTS = new Set<ZenroEvent["type"]>([
  "run.ended",
  "conversation.archived",
  "conversation.unarchived",
  "worktree.created",
  "worktree.state_changed",
  "worktree.published",
  "git.progress",
]);

/* dispatch_unknown runs never emit run.ended */
const CHAT_USAGE_EVENTS = new Set<ZenroEvent["type"]>([
  "run.started",
  "run.dispatch_unknown",
  "run.context",
  "run.compacted",
  "run.ended",
]);

/* folded turns leave the minimap and its bookmarks */
const REWIND_EVENTS = new Set<ZenroEvent["type"]>([
  "conversation.rewound",
  "conversation.rewind_undone",
]);

/* a turn parks or takes a warm agent */
const WARM_EVENTS = new Set<ZenroEvent["type"]>([
  "run.started",
  "run.ended",
  "conversation.archived",
  "conversation.settings_changed",
]);

export function staleKeys(envKey: string, event: ZenroEvent | null): (readonly unknown[])[] {
  if (event === null) {
    return [envRootKey(envKey)];
  }

  const keys: (readonly unknown[])[] = [conversationsKey(envKey)];

  if (event.type.startsWith("project.") || event.type === "conversation.created") {
    keys.push(["env", envKey, "projects"]);
  }

  if (GIT_EVENTS.has(event.type)) {
    keys.push(
      ["env", envKey, "worktrees"],
      ["env", envKey, "diff"],
      ["env", envKey, "git-status"],
      archivedKey(envKey),
    );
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
      timelineTurnsKey(envKey, event.conversation_id),
      bookmarksKey(envKey, event.conversation_id),
      rewindStateKey(envKey, event.conversation_id),
      turnDiffsKey(envKey, event.conversation_id),
      turnPatchesKey(envKey, event.conversation_id),
      diffKey(envKey, event.conversation_id),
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
