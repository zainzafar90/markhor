import type { GroupMemberView } from "../contract/conversation/chat-group-contract.ts";
import {
  MAX_GROUP_TARGETS,
  MIN_GROUP_TARGETS,
  type CreateChatGroup,
} from "../contract/conversation/chat-group-request-contract.ts";
import { targetLabels } from "../chat-group/chat-group-labels.ts";
import { IN_FOLDER_BLOCKED } from "../chat-group/chat-group-rules.ts";
import type { MockGroup } from "./mock-chat-group-state.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { autoTitle } from "./mock-title.ts";

export function requestProblem(journal: MockJournal, body: CreateChatGroup): string | null {
  const count = body.targets.length;
  const first = body.targets[0];
  const open = first && journal.conversations.get(first.conversation_id);

  if (count < MIN_GROUP_TARGETS || count > MAX_GROUP_TARGETS) {
    return `a group takes ${MIN_GROUP_TARGETS} to ${MAX_GROUP_TARGETS} targets`;
  }

  if (open && open.blocks.length > 0) {
    return "a chat that already has messages cannot join a group";
  }

  if (
    body.placement === "in_folder" &&
    body.targets.some((each) => each.permission_mode !== "ask")
  ) {
    return IN_FOLDER_BLOCKED;
  }

  if (body.placement === "worktree" && open && open.worktreeId === null) {
    return "worktree placement needs a worktree chat";
  }

  const owned = (body.attachments ?? []).every(
    (id) => journal.uploads.get(id)?.conversationId === open?.id,
  );

  return owned ? null : "an attachment is not an uploaded file of the open chat";
}

export function newGroup(body: CreateChatGroup): MockGroup {
  const labels = targetLabels(body.targets);
  const members = body.targets.map((target, position): GroupMemberView => ({
    position,
    conversation_id: target.conversation_id,
    command_id: target.command_id,
    label: labels[position] ?? target.harness,
    harness: target.harness,
    model: target.model,
    effort: target.effort,
    state: "failed",
    failure: "not started yet",
    worktree_id: null,
  }));

  return {
    request: body,
    title: autoTitle(body.text) ?? "New chat",
    createdAt: nowIso(),
    members,
    kept: null,
  };
}
