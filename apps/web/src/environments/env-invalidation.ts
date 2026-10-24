import type { ZenroEvent } from "../contract/event-contract.ts";
import { archivedKey, conversationsKey, envRootKey } from "./env-query-keys.ts";

/* git work runs only when something git-related moved */
const GIT_EVENTS = new Set<ZenroEvent["type"]>([
  "run.ended",
  "conversation.archived",
  "conversation.unarchived",
  "worktree.created",
  "worktree.state_changed",
  "worktree.published",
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
    keys.push(["env", envKey, "worktrees"], ["env", envKey, "diff"], archivedKey(envKey));
  }

  return keys;
}
