import { readActiveRun, type ActiveRun } from "./active-run-contract.ts";
import { APPROVAL_STATUSES, type ApprovalStatus } from "./approval-contract.ts";
import { readOptionalFlag, readOptionalRefs, type AttachmentRef } from "./attachment-contract.ts";
import { COMMAND_STATUSES, type CommandStatus } from "./command-contract.ts";
import {
  COMPACTION_KEYS,
  readCompactionBlockBody,
  type CompactionBlockBody,
} from "./context-contract.ts";
import {
  fail,
  readExact,
  readNullableUuid,
  readOptionalUuid,
  readTag,
  readUuid,
  type Reader,
} from "./contract-reader.ts";
import { readQuestionBlockBody, type QuestionBlockBody } from "./question-contract.ts";
import { readReconciled, type Reconciled } from "./reconcile-contract.ts";
import { readRunEnded, type RunEnded } from "./run-end-contract.ts";

export { RUN_END_STATUSES, type RunEndStatus } from "./run-end-contract.ts";

export type BlockBody =
  | {
      kind: "user_text";
      text: string;
      status: CommandStatus;
      recovery: Reconciled | null;
      /* absent when the message has none */
      attachments?: AttachmentRef[];
      /* absent for imported messages */
      sent_at?: string;
      /* absent unless bookmarked */
      bookmarked?: boolean;
    }
  | { kind: "assistant_text"; text: string }
  | { kind: "reasoning"; text: string }
  | {
      kind: "tool";
      tool_id: string;
      name: string;
      input_preview: string;
      input_blob_id: string | null;
      is_error: boolean | null;
      output_preview: string | null;
      blob_id: string | null;
    }
  | ({ kind: "run_status" } & RunEnded)
  | { kind: "notice"; text: string }
  | {
      kind: "approval";
      approval_id: string;
      tool_name: string;
      summary: string;
      status: ApprovalStatus;
    }
  | QuestionBlockBody
  | CompactionBlockBody
  /* a fork's copied history ends here */
  | { kind: "fork_seam"; source_conversation_id: string; source_title: string };

export type Block = {
  block_id: string;
  ordinal: number;
  command_id: string | null;
  run_id: string | null;
  /* the rewind that folded it away; absent unless so */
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
};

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
};

const OPTIONAL_KEYS: Partial<Record<BlockBody["kind"], readonly string[]>> = {
  run_status: ["reason"],
  user_text: ["attachments", "sent_at", "bookmarked"],
};

function readUserMarks(block: Reader): { sent_at?: string; bookmarked?: boolean } {
  const sentAt = block.raw("sent_at") === undefined ? undefined : block.str("sent_at");

  return {
    ...(sentAt !== undefined && { sent_at: sentAt }),
    ...(readOptionalFlag(block, "bookmarked") && { bookmarked: true }),
  };
}

function readRewound(block: Reader): { rewound?: string } {
  const rewind = readOptionalUuid(block, "rewound");

  return rewind === null ? {} : { rewound: rewind };
}

function readBody(kind: BlockBody["kind"], block: Reader): BlockBody {
  switch (kind) {
    case "user_text": {
      const recovery = block.raw("recovery");
      const attachments = readOptionalRefs(block, "attachments");

      return {
        kind,
        text: block.str("text"),
        status: block.oneOf("status", COMMAND_STATUSES),
        recovery: recovery === null ? null : readReconciled(recovery, `${block.path}.recovery`),
        ...(attachments.length > 0 && { attachments }),
        ...readUserMarks(block),
      };
    }
    case "assistant_text":
    case "reasoning": {
      return { kind, text: block.str("text") };
    }
    case "tool": {
      return {
        kind,
        tool_id: block.str("tool_id"),
        name: block.str("name"),
        input_preview: block.str("input_preview"),
        input_blob_id: block.nullableStr("input_blob_id"),
        is_error: block.nullableBool("is_error"),
        output_preview: block.nullableStr("output_preview"),
        blob_id: block.nullableStr("blob_id"),
      };
    }
    case "run_status": {
      return { kind, ...readRunEnded(block) };
    }
    case "notice": {
      return { kind, text: block.str("text") };
    }
    case "approval": {
      return {
        kind,
        approval_id: readUuid(block, "approval_id"),
        tool_name: block.str("tool_name"),
        summary: block.str("summary"),
        status: block.oneOf("status", APPROVAL_STATUSES),
      };
    }
    case "question": {
      return readQuestionBlockBody(block);
    }
    case "compaction": {
      return readCompactionBlockBody(block);
    }
    case "fork_seam": {
      return {
        kind,
        source_conversation_id: readUuid(block, "source_conversation_id"),
        source_title: block.str("source_title"),
      };
    }
  }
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
    ["active_run"],
  );
  const activeRun = page.raw("active_run");

  return {
    environment_id: readUuid(page, "environment_id"),
    journal_generation: page.uint("journal_generation"),
    seq: page.uint("seq"),
    blocks: page.list("blocks").map((block, index) => readBlock(block, `page.blocks[${index}]`)),
    next_before: page.nullableUint("next_before"),
    ...(activeRun !== undefined && { active_run: readActiveRun(activeRun, "page.active_run") }),
  };
}
