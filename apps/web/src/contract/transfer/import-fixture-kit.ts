import {
  readImportSession,
  readImportStatusReply,
  readSessionImportedReply,
  readSessionList,
} from "./session-import-contract.ts";
import { readTodoListReply } from "../run/todo-contract.ts";

export const IMPORT_READERS: Record<string, (value: unknown) => unknown> = {
  "session-list.json": readSessionList,
  "session-import.json": readImportSession,
  "reply-session-imported.json": readSessionImportedReply,
  "reply-import-status.json": readImportStatusReply,
  "reply-import-status-none.json": readImportStatusReply,
  "reply-todos.json": readTodoListReply,
};
