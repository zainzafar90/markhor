import type { Block, BlockBody } from "../../contract/run/block-contract.ts";
import { userBlockId } from "../../contract/run/block-ids.ts";
import type { CommandStatus } from "../../contract/run/command-contract.ts";
import type { MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { RunStarted } from "../../contract/run/run-basic-event-contract.ts";
import { foldApprovalRequested, foldApprovalResolved } from "./transcript-fold-approval.ts";
import { foldBookmarked } from "./transcript-fold-bookmark.ts";
import { foldAccepted, foldResolved, foldSteer } from "./transcript-fold-command.ts";
import { foldCompacted } from "./transcript-fold-compaction.ts";
import { foldFolderChanged } from "./transcript-fold-folder.ts";
import { foldHandoff } from "./transcript-fold-handoff.ts";
import { foldQueueEdit } from "./transcript-fold-queue.ts";
import { foldRewindInterrupted, foldRewindUndone, foldRewound } from "./transcript-fold-rewind.ts";
import { foldQuestionAnswered, foldQuestionAsked } from "./transcript-fold-question.ts";
import { foldImported } from "./transcript-fold-import.ts";
import { foldEnded, foldNotice } from "./transcript-fold-run-end.ts";
import { ranBy } from "../turn-agent/transcript-turn-ran-by.ts";
import { foldToolCall, foldToolResult } from "./transcript-fold-tool.ts";

export type FoldLookup = {
  get(blockId: string): Block | undefined;
  nextOrdinal(): number;
  /* loaded blocks at or after the ordinal */
  from(ordinal: number): readonly Block[];
  /* loaded blocks one rewind folded */
  rewoundBy(rewindId: string): readonly Block[];
};

function userBlock(
  lookup: FoldLookup,
  commandId: string | null,
): Array<Extract<Block, { kind: "user_text" }>> {
  const block = commandId === null ? undefined : lookup.get(userBlockId(commandId));

  return block?.kind === "user_text" ? [block] : [];
}

function withStatus(lookup: FoldLookup, commandId: string | null, status: CommandStatus): Block[] {
  return userBlock(lookup, commandId)
    .filter((block) => block.status !== status)
    .map((block) => ({ ...block, status }));
}

/* the server moves it to the end too */
function startedUserBlock(
  lookup: FoldLookup,
  commandId: string | null,
  started: RunStarted,
): Block[] {
  return userBlock(lookup, commandId).map((block) => ({
    ...block,
    ...ranBy(started),
    status: "running",
    ordinal: lookup.nextOrdinal(),
  }));
}

function created(event: MarkhorEvent, lookup: FoldLookup, blockId: string, body: BlockBody): Block {
  return {
    block_id: blockId,
    ordinal: lookup.nextOrdinal(),
    command_id: event.command_id,
    run_id: event.run_id,
    ...body,
  };
}

function foldDelta(
  event: Extract<MarkhorEvent, { type: "run.text" | "run.reasoning" }>,
  lookup: FoldLookup,
): Block[] {
  const existing = lookup.get(event.data.block_id);

  if (existing?.kind === "assistant_text" || existing?.kind === "reasoning") {
    return [{ ...existing, text: existing.text + event.data.text }];
  }

  const kind = event.type === "run.text" ? "assistant_text" : "reasoning";

  return [created(event, lookup, event.data.block_id, { kind, text: event.data.text })];
}

export function foldEvent(event: MarkhorEvent, lookup: FoldLookup): Block[] {
  switch (event.type) {
    case "command.accepted": {
      return foldAccepted(event, lookup);
    }
    case "message.bookmarked": {
      return foldBookmarked(event, lookup);
    }
    case "command.edited":
    case "queue.reordered": {
      return foldQueueEdit(event, lookup);
    }
    case "command.requeued":
    case "command.promoted":
    case "run.steer_delivered": {
      return foldSteer(event, lookup);
    }
    case "command.resolved": {
      return foldResolved(event, lookup);
    }
    case "run.started": {
      return startedUserBlock(lookup, event.command_id, event.data);
    }
    case "run.dispatch_unknown": {
      return withStatus(lookup, event.command_id, "dispatch_unknown");
    }
    case "run.text":
    case "run.reasoning": {
      return foldDelta(event, lookup);
    }
    case "run.tool_call": {
      return foldToolCall(event, lookup);
    }
    case "run.tool_result": {
      return foldToolResult(event, lookup);
    }
    case "run.ended": {
      return [
        ...withStatus(lookup, event.command_id, event.data.status),
        ...foldEnded(event, lookup),
      ];
    }
    case "run.notice": {
      return foldNotice(event, lookup);
    }
    case "run.approval_requested": {
      return foldApprovalRequested(event, lookup);
    }
    case "run.approval_resolved": {
      return foldApprovalResolved(event, lookup);
    }
    case "run.question_asked": {
      return foldQuestionAsked(event, lookup);
    }
    case "run.question_answered": {
      return foldQuestionAnswered(event, lookup);
    }
    case "run.compacted": {
      return foldCompacted(event, lookup);
    }
    case "run.reconciled": {
      return userBlock(lookup, event.command_id).map((block) => ({
        ...block,
        recovery: event.data,
      }));
    }
    case "run.handoff": {
      return foldHandoff(event, lookup);
    }
    case "conversation.folder_changed": {
      return foldFolderChanged(event, lookup);
    }
    case "conversation.message_imported": {
      return foldImported(event, lookup);
    }
    case "conversation.rewound": {
      return foldRewound(event, lookup);
    }
    case "conversation.rewind_undone": {
      return foldRewindUndone(event, lookup);
    }
    case "conversation.rewind_interrupted": {
      return foldRewindInterrupted(event, lookup);
    }
    case "conversation.parked_reply": {
      const { block_id: blockId, text } = event.data;

      return lookup.get(blockId)
        ? []
        : [created(event, lookup, blockId, { kind: "assistant_text", text })];
    }
    case "conversation.parked_tool": {
      const { block_id: blockId, text } = event.data;

      return lookup.get(blockId) ? [] : [created(event, lookup, blockId, { kind: "notice", text })];
    }
    case "conversation.created":
    case "conversation.imported":
    case "run.todos":
    case "conversation.titled":
    case "conversation.settings_changed":
    case "conversation.marked":
    case "queue.paused":
    case "queue.resumed":
    case "run.usage":
    case "run.context":
    case "run.compacting":
    case "run.mcp_server":
    case "run.commands_changed":
    case "usage.limits_observed":
    case "conversation.archived":
    case "conversation.unarchived":
    case "project.created":
    case "project.updated":
    case "project.removed":
    case "project.agent_tools_changed":
    case "worktree.created":
    case "worktree.state_changed":
    case "worktree.published":
    case "git.progress":
    case "pr.updated":
    case "file.saved":
    case "mcp.tool_called":
    case "conversation.agent_switched":
    case "conversation.forked":
    case "conversation.moved_in":
    case "conversation.blocks_moved":
    case "conversation.moved_out":
    case "run.native_turn":
    case "schedule.changed":
    case "accounts.changed":
    case "checkpoint.captured": {
      return [];
    }
  }
}
