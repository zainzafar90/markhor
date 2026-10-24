import { APPROVAL_STATUSES, type ApprovalStatus } from "./approval-contract.ts";
import { COMMAND_STATUSES, type CommandStatus } from "./command-contract.ts";
import {
  fail,
  readExact,
  readNullableUuid,
  readTag,
  readUuid,
  type Reader,
} from "./contract-reader.ts";
import { readQuestionBlockBody, type QuestionBlockBody } from "./question-contract.ts";
import { readReconciled, type Reconciled } from "./reconcile-contract.ts";

export const RUN_END_STATUSES = ["completed", "failed", "interrupted"] as const;

export type RunEndStatus = (typeof RUN_END_STATUSES)[number];

export type BlockBody =
  | { kind: "user_text"; text: string; status: CommandStatus; recovery: Reconciled | null }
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
  | { kind: "run_status"; status: RunEndStatus; error: string | null }
  | {
      kind: "approval";
      approval_id: string;
      tool_name: string;
      summary: string;
      status: ApprovalStatus;
    }
  | QuestionBlockBody;

export type Block = {
  block_id: string;
  ordinal: number;
  command_id: string | null;
  run_id: string | null;
} & BlockBody;

export type BlockPage = {
  environment_id: string;
  journal_generation: number;
  seq: number;
  blocks: Block[];
  next_before: number | null;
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
  approval: ["approval_id", "tool_name", "summary", "status"],
  question: ["question_id", "questions", "status", "answers"],
};

function readBody(kind: BlockBody["kind"], block: Reader): BlockBody {
  switch (kind) {
    case "user_text": {
      const recovery = block.raw("recovery");

      return {
        kind,
        text: block.str("text"),
        status: block.oneOf("status", COMMAND_STATUSES),
        recovery: recovery === null ? null : readReconciled(recovery, `${block.path}.recovery`),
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
      return {
        kind,
        status: block.oneOf("status", RUN_END_STATUSES),
        error: block.nullableStr("error"),
      };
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

  const block = readExact(value, path, [...BASE_KEYS, ...BODY_KEYS[kind]]);

  return {
    block_id: block.str("block_id"),
    ordinal: block.uint("ordinal"),
    command_id: readNullableUuid(block, "command_id"),
    run_id: readNullableUuid(block, "run_id"),
    ...readBody(kind, block),
  };
}

export function readBlockPage(value: unknown): BlockPage {
  const page = readExact(value, "page", [
    "environment_id",
    "journal_generation",
    "seq",
    "blocks",
    "next_before",
  ]);

  return {
    environment_id: readUuid(page, "environment_id"),
    journal_generation: page.uint("journal_generation"),
    seq: page.uint("seq"),
    blocks: page.list("blocks").map((block, index) => readBlock(block, `page.blocks[${index}]`)),
    next_before: page.nullableUint("next_before"),
  };
}

export function userBlockId(commandId: string): string {
  return `cmd:${commandId}`;
}

export function textBlockId(runId: string, index: number): string {
  return `txt:${runId}:${index}`;
}

export function recoveredTextBlockId(runId: string): string {
  return `txt:${runId}:recovered`;
}

export function isRecoveredText(block: Block): boolean {
  return (
    block.kind === "assistant_text" &&
    block.run_id !== null &&
    block.block_id === recoveredTextBlockId(block.run_id)
  );
}

export function reasoningBlockId(runId: string, index: number): string {
  return `rsn:${runId}:${index}`;
}

export function toolBlockId(runId: string, toolId: string): string {
  return `tool:${runId}:${toolId}`;
}

export function runStatusBlockId(runId: string): string {
  return `run:${runId}`;
}
