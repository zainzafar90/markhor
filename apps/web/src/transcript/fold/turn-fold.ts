import type { Block } from "../../contract/run/block-contract.ts";
import { isPlanBlock } from "../../plans/plan-card-model.ts";

export type WorkMode = "folded" | "open";

/* one finished turn's work, behind one row */
export type TurnFold = {
  runId: string;
  /* hidden block ids in order */
  ids: readonly string[];
  /* the run_status block; it keeps the changes row */
  statusId: string;
};

export type TurnFolds = {
  /* every hidden id */
  work: ReadonlyMap<string, TurnFold>;
  ends: ReadonlyMap<string, TurnFold>;
};

export const NO_TURN_FOLDS: TurnFolds = { work: new Map(), ends: new Map() };

type Lookup = { get(blockId: string): Block | undefined };

type RunBlocks = { ids: string[]; blocks: Block[]; status: Block | null };

/* unanswered approval or question keeps it open */
function needsPerson(block: Block): boolean {
  if (block.kind === "approval") {
    return block.status === "pending" || block.status === "expired";
  }

  return block.kind === "question" && (block.status === "pending" || block.status === "expired");
}

/* failures stay visible in place */
export function isFailedTool(block: Block | undefined): boolean {
  return block?.kind === "tool" && block.is_error === true;
}

/* one run, one fold per group */
export function groupPartition(
  blockId: string,
  block: Block | undefined,
  turns: TurnFolds,
): string {
  return `${block?.run_id ?? ""}|${turns.work.get(blockId)?.runId ?? ""}`;
}

function isWork(block: Block): boolean {
  if (block.kind === "tool") {
    return !isPlanBlock(block);
  }

  return block.kind === "assistant_text" || block.kind === "reasoning";
}

function bucketByRun(order: readonly string[], lookup: Lookup): Map<string, RunBlocks> {
  const runs = new Map<string, RunBlocks>();

  for (const id of order) {
    const block = lookup.get(id);

    if (block?.run_id === undefined || block.run_id === null) {
      continue;
    }

    const run = runs.get(block.run_id) ?? { ids: [], blocks: [], status: null };

    run.ids.push(id);
    run.blocks.push(block);
    run.status = block.kind === "run_status" ? block : run.status;
    runs.set(block.run_id, run);
  }

  return runs;
}

type Entry = { id: string; block: Block };

/* trailing text is the answer */
function answerIds(entries: readonly Entry[]): ReadonlySet<string> {
  const answer = new Set<string>();
  const stream = entries.filter(({ block }) => isWork(block) || isPlanBlock(block));

  for (const { id, block } of stream.toReversed()) {
    if (block.kind !== "assistant_text") {
      break;
    }

    answer.add(id);
  }

  return answer;
}

function foldOf(runId: string, run: RunBlocks): TurnFold | null {
  if (run.status?.kind !== "run_status" || run.status.status !== "completed") {
    return null;
  }

  if (run.blocks.some(needsPerson)) {
    return null;
  }

  const entries = run.ids.flatMap((id, index) => {
    const block = run.blocks[index];

    return block === undefined ? [] : [{ id, block }];
  });
  const answer = answerIds(entries);
  const hidden = entries.filter(
    ({ id, block }) => isWork(block) && !answer.has(id) && !isFailedTool(block),
  );

  if (hidden.length === 0) {
    return null;
  }

  return {
    runId,
    ids: hidden.map(({ id }) => id),
    statusId: run.status.block_id,
  };
}

/* one pass over the loaded order */
export function foldTurns(
  order: readonly string[],
  lookup: Lookup,
  mode: WorkMode,
  isRewound: (blockId: string) => boolean = () => false,
): TurnFolds {
  if (mode === "open") {
    return NO_TURN_FOLDS;
  }

  const work = new Map<string, TurnFold>();
  const ends = new Map<string, TurnFold>();

  for (const [runId, run] of bucketByRun(order, lookup)) {
    const fold = run.ids.some(isRewound) ? null : foldOf(runId, run);

    if (fold === null) {
      continue;
    }

    fold.ids.forEach((id) => work.set(id, fold));
    ends.set(fold.statusId, fold);
  }

  return { work, ends };
}
