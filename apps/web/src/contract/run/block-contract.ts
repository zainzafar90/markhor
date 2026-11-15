import { readActiveRun, type ActiveRun } from "../conversation/active-run-contract.ts";
import { readImportInfo, type ImportInfo } from "../transfer/session-import-contract.ts";
import { readTodoListReply, type TodoListReply } from "./todo-contract.ts";
import { readBody, type BlockBody } from "./block-body-contract.ts";
import { COMPACTION_KEYS } from "../conversation/context-contract.ts";
import { HANDOFF_FACT_KEYS, HANDOFF_FACT_OPTIONAL } from "../transfer/handoff-event-contract.ts";
import {
  fail,
  readExact,
  readNullableUuid,
  readOptionalUuid,
  readTag,
  readUuid,
  type Reader,
} from "../contract-reader.ts";

export { RUN_END_STATUSES, type RunEndStatus } from "./run-end-contract.ts";
export type { BlockBody } from "./block-body-contract.ts";

export type Block = {
  block_id: string;
  ordinal: number;
  command_id: string | null;
  run_id: string | null;
  /* rewind that folded it; absent unless folded */
  rewound?: string;
} & BlockBody;

export type BlockPage = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  blocks: Block[];
  next_before: number | null;
  /* absent unless a run is going */
  active_run?: ActiveRun;
  /* newest page only; why queued sends wait */
  queue_skip?: QueueSkipReason;
  /* newest page only; absent: born in Markhor */
  import?: ImportInfo;
  /* newest page only; marks chat open */
  todos?: TodoListReply;
};

const QUEUE_SKIP_REASONS = ["folder_busy", "restore_blocked"] as const;

export type QueueSkipReason = (typeof QUEUE_SKIP_REASONS)[number];

const BASE_KEYS = ["block_id", "ordinal", "command_id", "run_id", "kind"];

const BODY_KEYS: Record<BlockBody["kind"], readonly string[]> = {
  user_text: ["text", "status", "recovery"],
  assistant_text: ["text"],
  reasoning: ["text"],
  tool: [
    "tool_id",
    "name",
    "input_preview",
    "input_blob_id",
    "is_error",
    "output_preview",
    "blob_id",
  ],
  run_status: ["status", "error"],
  notice: ["text"],
  approval: ["approval_id", "tool_name", "summary", "status"],
  question: ["question_id", "questions", "status", "answers"],
  compaction: COMPACTION_KEYS,
  fork_seam: ["source_conversation_id", "source_title"],
  agent_switch: HANDOFF_FACT_KEYS,
};

const OPTIONAL_KEYS: Partial<Record<BlockBody["kind"], readonly string[]>> = {
  run_status: ["reason", "account", "started_at", "ended_at"],
  user_text: ["attachments", "sent_at", "bookmarked", "ran_by"],
  agent_switch: HANDOFF_FACT_OPTIONAL,
  approval: ["can_allow_session", "origin"],
  compaction: ["trigger"],
  tool: ["facts", "images"],
};

function readRewound(block: Reader): { rewound?: string } {
  const rewind = readOptionalUuid(block, "rewound");

  return rewind === null ? {} : { rewound: rewind };
}

function isBlockKind(value: string): value is BlockBody["kind"] {
  return Object.hasOwn(BODY_KEYS, value);
}

export function readBlock(value: unknown, path: string): Block {
  const kind = readTag(value, path, "kind");

  if (!isBlockKind(kind)) {
    return fail(`${path}.kind`, `unknown block kind "${kind}"`);
  }

  const optional = [...(OPTIONAL_KEYS[kind] ?? []), "rewound"];
  const block = readExact(value, path, [...BASE_KEYS, ...BODY_KEYS[kind]], optional);

  return {
    block_id: block.str("block_id"),
    ordinal: block.uint("ordinal"),
    command_id: readNullableUuid(block, "command_id"),
    run_id: readNullableUuid(block, "run_id"),
    ...readRewound(block),
    ...readBody(kind, block),
  };
}

export function readBlockPage(value: unknown): BlockPage {
  const page = readExact(
    value,
    "page",
    ["environment_id", "journal_generation", "seq", "blocks", "next_before"],
    ["active_run", "queue_skip", "import", "todos"],
  );
  const activeRun = page.raw("active_run");
  const skip = page.nullableOneOf("queue_skip", QUEUE_SKIP_REASONS);
  const info = page.raw("import");
  const todos = page.raw("todos");

  return {
    environment_id: readUuid(page, "environment_id"),
    journal_generation: page.uint("journal_generation"),
    seq: page.uint("seq"),
    blocks: page.list("blocks").map((block, index) => readBlock(block, `page.blocks[${index}]`)),
    next_before: page.nullableUint("next_before"),
    ...(activeRun !== undefined && { active_run: readActiveRun(activeRun, "page.active_run") }),
    ...(skip !== null && { queue_skip: skip }),
    ...(info !== undefined && { import: readImportInfo(info, "page.import") }),
    ...(todos !== undefined && { todos: readTodoListReply(todos) }),
  };
}
