import type { ApiResult } from "../../api/markhor-api.ts";
import type { DiffFile } from "../../contract/git/git-contract.ts";
import type {
  HeadMove,
  TurnDiffReply,
  TurnList,
  TurnState,
  TurnSummary,
  TurnUntil,
} from "../../contract/git/turn-diff-contract.ts";
import { diffTotals } from "../../git/diff-summary.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { listed, treeOf } from "./mock-turn-files.ts";
import { mockSpan, runsOf, type Run } from "./mock-turn-span.ts";

/* what one seeded turn changed, in the order the chat ran them */
export type MockTurnDiff = {
  files: DiffFile[];
  state?: TurnState;
  reason?: TurnSummary["reason"];
  headMoved?: HeadMove;
};

function promptOf(conversation: MockConversation, commandId: string | null): string {
  const user = conversation.blocks.find(
    (block) => block.kind === "user_text" && block.command_id === commandId,
  );

  return user?.kind === "user_text" ? (user.text.split("\n")[0] ?? "").slice(0, 120) : "";
}

function summaryOf(
  conversation: MockConversation,
  run: Run,
  index: number,
  seeded: MockTurnDiff | undefined,
): TurnSummary {
  const files = seeded?.files ?? [];
  const totals = diffTotals(files);

  return {
    run_id: run.runId,
    number: index + 1,
    prompt: promptOf(conversation, run.commandId),
    state: run.running ? "running" : (seeded?.state ?? "ready"),
    reason: seeded?.reason ?? null,
    files: totals.files,
    added: totals.additions,
    deleted: totals.deletions,
    skipped: 0,
    head_moved: seeded?.headMoved ?? null,
  };
}

export function mockTurnList(journal: MockJournal, conversationId: string): ApiResult<TurnList> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  const seeded = journal.workspace.turnDiffs.get(conversationId) ?? [];
  const turns = runsOf(conversation).map((run, index) =>
    summaryOf(conversation, run, index, seeded[index]),
  );

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    turns,
  });
}

export function mockTurnDiff(
  journal: MockJournal,
  conversationId: string,
  runId: string,
  until: TurnUntil,
): ApiResult<TurnDiffReply> {
  const span = mockSpan(journal, conversationId, runId, until);

  if (span.kind !== "ok") {
    return span;
  }

  const { files, standsIn, headMoved } = span.value;
  const totals = diffTotals(files);

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    from_run_id: runId,
    until,
    stands_in: standsIn,
    head_moved: headMoved,
    tree: treeOf(files),
    files: files.map(listed),
    total_files: totals.files,
    additions: totals.additions,
    deletions: totals.deletions,
    truncated: false,
    skipped: [],
    skipped_total: 0,
  });
}
