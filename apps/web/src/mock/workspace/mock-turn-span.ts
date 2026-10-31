import type { ApiResult } from "../../api/markhor-api.ts";
import type { DiffFile } from "../../contract/git/git-contract.ts";
import type { HeadMove, TurnUntil } from "../../contract/git/turn-diff-contract.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";

export type Run = { runId: string; commandId: string | null; running: boolean };

export function runsOf(conversation: MockConversation): Run[] {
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

export type MockSpan = { files: DiffFile[]; standsIn: boolean; headMoved: HeadMove | null };

/* the span's files, or the refusal the server would give */
export function mockSpan(
  journal: MockJournal,
  conversationId: string,
  runId: string,
  until: TurnUntil,
): ApiResult<MockSpan> {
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

  return ok(200, {
    files,
    standsIn: seeded?.state === "stand_in",
    headMoved: seeded?.headMoved ?? null,
  });
}
