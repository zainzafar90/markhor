import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";
import { GROUP_PLACEMENTS, type GroupPlacement } from "./chat-group-request-contract.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";

export const MEMBER_STATES = ["started", "failed"] as const;

export type MemberState = (typeof MEMBER_STATES)[number];

export type GroupMemberView = {
  position: number;
  conversation_id: string;
  command_id: string;
  label: string;
  harness: Harness;
  model: string | null;
  effort: string | null;
  state: MemberState;
  /* failed only; a retry with the same ids starts it */
  failure: string | null;
  worktree_id: string | null;
};

export type ChatGroupView = {
  group_id: string;
  title: string;
  placement: GroupPlacement;
  project_id: string | null;
  created_at: string;
  members: GroupMemberView[];
};

export type ChatGroupReply = { environment_id: string; replayed: boolean; group: ChatGroupView };

export type ChatGroupList = { environment_id: string; groups: ChatGroupView[] };

export type DiscardedGroupChat = { conversation_id: string; worktree_id: string | null };

export type KeepGroupReply = {
  environment_id: string;
  replayed: boolean;
  group_id: string;
  kept: string;
  archived: DiscardedGroupChat[];
};

const MEMBER_KEYS = [
  "position",
  "conversation_id",
  "command_id",
  "label",
  "harness",
  "model",
  "effort",
  "state",
  "failure",
  "worktree_id",
];

const GROUP_KEYS = ["group_id", "title", "placement", "project_id", "created_at", "members"];

function readMember(value: unknown, path: string): GroupMemberView {
  const member = readExact(value, path, MEMBER_KEYS);

  return {
    position: member.uint("position"),
    conversation_id: readUuid(member, "conversation_id"),
    command_id: readUuid(member, "command_id"),
    label: member.str("label"),
    harness: member.oneOf("harness", HARNESSES),
    model: member.nullableStr("model"),
    effort: member.nullableStr("effort"),
    state: member.oneOf("state", MEMBER_STATES),
    failure: member.nullableStr("failure"),
    worktree_id: readNullableUuid(member, "worktree_id"),
  };
}

function readGroup(value: unknown, path: string): ChatGroupView {
  const group = readExact(value, path, GROUP_KEYS);

  return {
    group_id: readUuid(group, "group_id"),
    title: group.str("title"),
    placement: group.oneOf("placement", GROUP_PLACEMENTS),
    project_id: readNullableUuid(group, "project_id"),
    created_at: group.str("created_at"),
    members: group
      .list("members")
      .map((item, index) => readMember(item, `${path}.members[${index}]`)),
  };
}

export function readChatGroupReply(value: unknown): ChatGroupReply {
  const reply = readExact(value, "chat_group", ["environment_id", "replayed", "group"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    group: readGroup(reply.raw("group"), "chat_group.group"),
  };
}

export function readChatGroupList(value: unknown): ChatGroupList {
  const list = readExact(value, "chat_groups", ["environment_id", "groups"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    groups: list
      .list("groups")
      .map((item, index) => readGroup(item, `chat_groups.groups[${index}]`)),
  };
}

function readDiscarded(value: unknown, path: string): DiscardedGroupChat {
  const chat = readExact(value, path, ["conversation_id", "worktree_id"]);

  return {
    conversation_id: readUuid(chat, "conversation_id"),
    worktree_id: readNullableUuid(chat, "worktree_id"),
  };
}

export function readKeepGroupReply(value: unknown): KeepGroupReply {
  const reply = readExact(value, "chat_group_keep_reply", [
    "environment_id",
    "replayed",
    "group_id",
    "kept",
    "archived",
  ]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    group_id: readUuid(reply, "group_id"),
    kept: readUuid(reply, "kept"),
    archived: reply
      .list("archived")
      .map((item, index) => readDiscarded(item, `chat_group_keep_reply.archived[${index}]`)),
  };
}
