import { APPROVAL_STATUSES, type ApprovalStatus } from "./approval-contract.ts";
import {
  readOptionalFlag,
  readOptionalRefs,
  type AttachmentRef,
} from "../workspace/attachment-contract.ts";
import { COMMAND_STATUSES, type CommandStatus } from "./command-contract.ts";
import {
  readCompactionBlockBody,
  type CompactionBlockBody,
} from "../conversation/context-contract.ts";
import { readRanBy, type RanBy } from "../block/block-ran-by-contract.ts";
import { readOptionalStr, readUuid, type Reader } from "../contract-reader.ts";
import { readHandoffFacts, type HandoffFacts } from "../transfer/handoff-event-contract.ts";
import { readQuestionBlockBody, type QuestionBlockBody } from "./question-contract.ts";
import { readReconciled, type Reconciled } from "../conversation/reconcile-contract.ts";
import { readRunEnded, type RunEnded } from "./run-end-contract.ts";
import { readToolFacts, type ToolFacts } from "./tool-facts-contract.ts";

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
      /* absent until a run started it */
      ran_by?: RanBy;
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
      /* absent for old rows; read as the default */
      facts?: ToolFacts;
      /* images the agent saw; absent when none kept */
      images?: AttachmentRef[];
    }
  | ({ kind: "run_status" } & RunEnded & {
        /* stored blocks only */
        started_at?: string;
        ended_at?: string;
      })
  | { kind: "notice"; text: string }
  | {
      kind: "approval";
      approval_id: string;
      tool_name: string;
      summary: string;
      status: ApprovalStatus;
      can_allow_session: boolean;
      origin?: string;
    }
  | QuestionBlockBody
  | CompactionBlockBody
  | ({ kind: "agent_switch" } & HandoffFacts)
  /* a fork's copied history ends here */
  | { kind: "fork_seam"; source_conversation_id: string; source_title: string };

function readUserMarks(block: Reader): {
  sent_at?: string;
  bookmarked?: boolean;
  ran_by?: RanBy;
} {
  const sentAt = block.raw("sent_at") === undefined ? undefined : block.str("sent_at");

  return {
    ...(sentAt !== undefined && { sent_at: sentAt }),
    ...(readOptionalFlag(block, "bookmarked") && { bookmarked: true }),
    ...readRanBy(block),
  };
}

export function readBody(kind: BlockBody["kind"], block: Reader): BlockBody {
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
      const facts = readToolFacts(block);
      const images = readOptionalRefs(block, "images");

      return {
        kind,
        ...(facts !== undefined && { facts }),
        ...(images.length > 0 && { images }),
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
        ...readRunEnded(block),
        ...(block.raw("started_at") === undefined ? {} : { started_at: block.str("started_at") }),
        ...(block.raw("ended_at") === undefined ? {} : { ended_at: block.str("ended_at") }),
      };
    }
    case "notice": {
      return { kind, text: block.str("text") };
    }
    case "approval": {
      const origin = readOptionalStr(block, "origin");

      return {
        kind,
        approval_id: readUuid(block, "approval_id"),
        tool_name: block.str("tool_name"),
        summary: block.str("summary"),
        status: block.oneOf("status", APPROVAL_STATUSES),
        can_allow_session: readOptionalFlag(block, "can_allow_session"),
        ...(origin === null ? {} : { origin }),
      };
    }
    case "question": {
      return readQuestionBlockBody(block);
    }
    case "compaction": {
      return readCompactionBlockBody(block);
    }
    case "agent_switch": {
      return { kind, ...readHandoffFacts(block) };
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
