import {
  readChatGroupList,
  readChatGroupReply,
  readKeepGroupReply,
} from "./chat-group-contract.ts";
import { readCreateChatGroup, readKeepGroupChat } from "./chat-group-request-contract.ts";

export const CHAT_GROUP_READERS: Record<string, (value: unknown) => unknown> = {
  "chat-group-create.json": readCreateChatGroup,
  "chat-group-create-acp.json": readCreateChatGroup,
  "chat-group-create-minimal.json": readCreateChatGroup,
  "chat-group-keep.json": readKeepGroupChat,
  "reply-chat-group.json": readChatGroupReply,
  "reply-chat-groups.json": readChatGroupList,
  "reply-chat-group-keep.json": readKeepGroupReply,
};

const CREATE_OPTIONAL = [
  "project_id",
  "acp_agent",
  "model",
  "effort",
  "permission_mode",
  "attachments",
  "images_as_files",
];

export const CHAT_GROUP_OPTIONAL: Record<string, readonly string[]> = {
  "chat-group-create.json": CREATE_OPTIONAL,
  "chat-group-create-acp.json": CREATE_OPTIONAL,
  "chat-group-create-minimal.json": CREATE_OPTIONAL,
};
