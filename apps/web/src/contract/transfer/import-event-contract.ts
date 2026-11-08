import { readExact } from "../contract-reader.ts";
import { HARNESSES, type Harness } from "../agent/harness-contract.ts";
import { IMPORTED_ROLES, type ImportedRole } from "./session-import-contract.ts";
import { readTodoItems, type TodoItem } from "../run/todo-contract.ts";

type SessionImported = {
  harness: Harness;
  native_session_id: string;
  source_path: string;
  total: number;
  shown: number;
};

export type ImportEventBody =
  | { type: "conversation.imported"; data: SessionImported }
  | {
      type: "conversation.message_imported";
      data: { block_id: string; role: ImportedRole; text: string };
    }
  | { type: "run.todos"; data: { items: TodoItem[]; explanation: string | null } };

const TYPES: readonly ImportEventBody["type"][] = [
  "conversation.imported",
  "conversation.message_imported",
  "run.todos",
];

export function importEventType(type: string): ImportEventBody["type"] | undefined {
  return TYPES.find((known) => known === type);
}

export function readImportEvent(
  type: ImportEventBody["type"],
  value: unknown,
  path: string,
): ImportEventBody {
  if (type === "run.todos") {
    const data = readExact(value, path, ["items"], ["explanation"]);

    return {
      type,
      data: {
        items: readTodoItems(data.list("items"), `${path}.items`),
        explanation: data.nullableStr("explanation"),
      },
    };
  }

  if (type === "conversation.message_imported") {
    const data = readExact(value, path, ["block_id", "role", "text"]);

    return {
      type,
      data: {
        block_id: data.str("block_id"),
        role: data.oneOf("role", IMPORTED_ROLES),
        text: data.str("text"),
      },
    };
  }

  const keys = ["harness", "native_session_id", "source_path", "total", "shown"];
  const data = readExact(value, path, keys);

  return {
    type,
    data: {
      harness: data.oneOf("harness", HARNESSES),
      native_session_id: data.str("native_session_id"),
      source_path: data.str("source_path"),
      total: data.uint("total"),
      shown: data.uint("shown"),
    },
  };
}
