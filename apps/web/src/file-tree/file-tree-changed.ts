import type { TurnSummary } from "../contract/git/turn-diff-contract.ts";
import { folderChain } from "./file-tree-rows.ts";

/* files opened since the turn named by runId */
export type SeenFiles = { runId: string | null; paths: ReadonlySet<string> };

export function nextSeen(seen: SeenFiles, runId: string, path: string): SeenFiles {
  if (seen.runId !== runId) {
    return { runId, paths: new Set([path]) };
  }

  return { runId, paths: new Set([...seen.paths, path]) };
}

/* unopened changed files and the folders above them */
export function dotPaths(
  changed: readonly string[],
  runId: string | null,
  seen: SeenFiles,
): Set<string> {
  const dots = new Set<string>();

  for (const path of changed) {
    if (seen.runId === runId && seen.paths.has(path)) {
      continue;
    }

    dots.add(path);

    for (const folder of folderChain(path)) {
      dots.add(folder);
    }
  }

  return dots;
}

/* the newest turn, if its files are saved and readable */
export function lastTurnRun(turns: readonly TurnSummary[]): string | null {
  let last: TurnSummary | null = null;

  for (const turn of turns) {
    if (last === null || turn.number > last.number) {
      last = turn;
    }
  }

  return last !== null && (last.state === "ready" || last.state === "stand_in")
    ? last.run_id
    : null;
}
