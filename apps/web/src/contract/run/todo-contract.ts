import { readExact, readUuid } from "../contract-reader.ts";

const TODO_STATUSES = ["pending", "in_progress", "completed"] as const;
export type TodoStatus = (typeof TODO_STATUSES)[number];

/* id: task tools only; snapshots key by position */
export type TodoItem = { id: string | null; text: string; status: TodoStatus };

export type TodoListReply = {
  environment_id: string;
  conversation_id: string;
  /* seq of source run.todos; 0: none */
  seq: number;
  items: TodoItem[];
  /* the note sent with that list; null: none */
  explanation: string | null;
};

function readItem(value: unknown, path: string): TodoItem {
  const item = readExact(value, path, ["id", "text", "status"]);

  return {
    id: item.nullableStr("id"),
    text: item.str("text"),
    status: item.oneOf("status", TODO_STATUSES),
  };
}

export function readTodoItems(items: unknown[], path: string): TodoItem[] {
  return items.map((item, index) => readItem(item, `${path}[${index}]`));
}

export function readTodoListReply(value: unknown): TodoListReply {
  const keys = ["environment_id", "conversation_id", "seq", "items"];
  const reply = readExact(value, "todos", keys, ["explanation"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    conversation_id: readUuid(reply, "conversation_id"),
    seq: reply.uint("seq"),
    items: readTodoItems(reply.list("items"), "todos.items"),
    explanation: reply.nullableStr("explanation"),
  };
}
