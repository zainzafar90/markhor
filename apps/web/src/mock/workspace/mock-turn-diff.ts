import type { ApiResult } from "../../api/zenro-api.ts";
import type { DiffFile } from "../../contract/git-contract.ts";
import type {
  HeadMove,
  TurnDiffReply,
  TurnList,
  TurnState,
  TurnSummary,
  TurnUntil,
} from "../../contract/turn-diff-contract.ts";
import { diffTotals } from "../../git/diff-summary.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";

/* what one seeded turn changed, in the order the chat ran them */
export type MockTurnDiff = {
  files: DiffFile[];
  state?: TurnState;
  reason?: TurnSummary["reason"];
  headMoved?: HeadMove;
};

type Run = { runId: string; commandId: string | null; running: boolean };

function runsOf(conversation: MockConversation): Run[] {
  const runs: Run[] = [];

  for (const block of conversation.blocks) {
    if (block.kind === "run_status" && block.run_id !== null) {
      runs.push({ runId: block.run_id, commandId: block.command_id, running: false });
    }
  }

  const active = conversation.activeRun;

  if (active) {
    runs.push({ runId: active.runId, commandId: active.commandId, running: true });
  }

  return runs;
}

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

/* later turns win; the folder now sits on top */
function mergedFiles(parts: readonly DiffFile[][]): DiffFile[] {
  const byPath = new Map<string, DiffFile>();

  for (const file of parts.flat()) {
    byPath.set(file.path, file);
  }

  return [...byPath.values()].toSorted((a, b) => a.path.localeCompare(b.path));
}

function filesFor(
  journal: MockJournal,
  conversationId: string,
  first: number,
  until: TurnUntil,
  runs: Run[],
): DiffFile[] | null {
  const seeded = journal.workspace.turnDiffs.get(conversationId) ?? [];
  const last = until.kind === "run" ? runs.findIndex((run) => run.runId === until.run_id) : first;

  if (last < first) {
    return null;
  }

  const through = until.kind === "now" ? runs.length - 1 : last;
  const parts = seeded.slice(first, through + 1).map((turn) => turn.files);

  if (until.kind === "now") {
    parts.push(journal.workspace.diffs.get(conversationId) ?? []);
  }

  return mergedFiles(parts);
}

export function mockTurnDiff(
  journal: MockJournal,
  conversationId: string,
  runId: string,
  until: TurnUntil,
): ApiResult<TurnDiffReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  const runs = runsOf(conversation);
  const first = runs.findIndex((run) => run.runId === runId);
  const seeded = journal.workspace.turnDiffs.get(conversationId)?.[first];

  if (first < 0) {
    return rejection(journal, "not_found", "no checkpoint for that turn");
  }

  if (seeded?.state === "dropped") {
    return rejection(journal, "checkpoint_unavailable", "No longer kept");
  }

  if (seeded?.state === "not_saved") {
    return rejection(journal, "checkpoint_unavailable", "Changes not saved for this turn");
  }

  if (runs[first]?.running && until.kind !== "now") {
    return rejection(journal, "invalid", "that turn is still running; ask for now");
  }

  const files = filesFor(journal, conversationId, first, until, runs);

  if (files === null) {
    return rejection(journal, "invalid", "a turn range must run forward");
  }

  const totals = diffTotals(files);

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    from_run_id: runId,
    until,
    stands_in: seeded?.state === "stand_in",
    head_moved: seeded?.headMoved ?? null,
    files,
    total_files: totals.files,
    additions: totals.additions,
    deletions: totals.deletions,
    truncated: false,
    skipped: [],
    skipped_total: 0,
  });
}
