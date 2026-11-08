import type { ApiResult } from "../api/api-result.ts";
import type {
  ChatGroupReply,
  GroupMemberView,
} from "../contract/conversation/chat-group-contract.ts";
import type {
  CreateChatGroup,
  GroupTarget,
} from "../contract/conversation/chat-group-request-contract.ts";
import { shareMockUploads } from "./mock-chat-group-share.ts";
import { groupReply, type MockGroup, type MockGroupState } from "./mock-chat-group-state.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { submitMockCommand } from "./mock-command-submit.ts";
import { newGroup, requestProblem } from "./mock-chat-group-rules.ts";

type Drain = (conversation: MockConversation) => void;

function createTargetChat(
  journal: MockJournal,
  body: CreateChatGroup,
  target: GroupTarget,
): ApiResult<unknown> {
  const mode = body.project_id === null ? null : body.placement;

  return createMockConversation(journal, {
    conversation_id: target.conversation_id,
    title: null,
    cwd: null,
    harness: target.harness,
    project_id: body.project_id,
    mode,
  });
}

function tune(chat: MockConversation, target: GroupTarget): void {
  if (target.model !== null) {
    chat.defaultModel = target.model;
  }

  if (target.effort !== null) {
    chat.controls = { ...chat.controls, effort: target.effort };
  }

  if (target.permission_mode !== null) {
    chat.controls = { ...chat.controls, permission_mode: target.permission_mode };
  }
}

function failed(member: GroupMemberView, result: ApiResult<unknown>): GroupMemberView {
  const reason = result.kind === "rejected" ? result.error.message : "no reply";

  return { ...member, state: "failed", failure: reason };
}

async function startMember(
  journal: MockJournal,
  group: MockGroup,
  position: number,
  drain: Drain,
): Promise<GroupMemberView> {
  const { request } = group;
  const target = request.targets[position];
  const member = group.members[position];

  if (!target || !member) {
    throw new Error(`mock: no target ${position}`);
  }

  const existing = journal.conversations.has(target.conversation_id);
  const made = existing ? ok(200, null) : createTargetChat(journal, request, target);
  const chat = journal.conversations.get(target.conversation_id);

  if (made.kind !== "ok" || !chat) {
    return failed(member, made);
  }

  tune(chat, target);

  const files = request.attachments ?? [];
  const attachments = existing ? files : shareMockUploads(journal, files, chat.id);
  const sent = await submitMockCommand(
    journal,
    chat.id,
    {
      command_id: target.command_id,
      kind: "queue_next",
      text: request.text,
      settings: { model: target.model },
      expected_run_id: null,
      expected_environment_id: null,
      ...(attachments.length > 0 && { attachments }),
      ...(request.images_as_files && { images_as_files: true }),
    },
    drain,
  );

  if (sent.kind !== "ok") {
    return failed(member, sent);
  }

  const title = `${group.title} · ${member.label}`;

  chat.title = title;
  chat.titleSource = "auto";
  emit(
    journal,
    chat,
    { runId: null, commandId: null },
    {
      type: "conversation.titled",
      data: { title, source: "auto" },
    },
  );

  return { ...member, state: "started", failure: null, worktree_id: chat.worktreeId };
}

async function startMembers(journal: MockJournal, group: MockGroup, drain: Drain): Promise<void> {
  for (const member of group.members) {
    if (member.state === "failed") {
      group.members[member.position] = await startMember(journal, group, member.position, drain);
    }
  }
}

export async function createMockGroup(
  journal: MockJournal,
  state: MockGroupState,
  body: CreateChatGroup,
  drain: Drain,
): Promise<ApiResult<ChatGroupReply>> {
  const existing = state.groups.get(body.group_id);

  if (existing) {
    if (JSON.stringify(existing.request) !== JSON.stringify(body)) {
      return rejection(
        journal,
        "group_id_conflict",
        "group_id was already used with a different request",
      );
    }

    await startMembers(journal, existing, drain);

    return ok(200, groupReply(journal, existing, true));
  }

  const problem = requestProblem(journal, body);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const group = newGroup(body);

  state.groups.set(body.group_id, group);
  await startMembers(journal, group, drain);

  return ok(201, groupReply(journal, group, false));
}
