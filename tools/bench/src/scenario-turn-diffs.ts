import { appendFile } from "node:fs/promises";
import { join } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { startZenro, type ZenroServer } from "./bench-server.ts";
import { openChat, playTurns, withHomeRepo } from "./scenario-checkpoints.ts";
import type { Artifacts } from "./bench-server.ts";

export const BIG_TURN_FILES = 200;
const EDIT_LINES = 25;

export type Timed = { ms: number; bytes: number; body: unknown };

export type TurnDiffsResult = {
  files: number;
  turns: number;
  rows: Timed[];
  bigTurn: Timed[];
  /* the first file's patch, read against the list's tree */
  firstPatch: Timed[];
  /* what the 200 patches add up to; the old reply carried all of them */
  bigTurnPatchBytes: number;
  bigTurnPatchLines: number;
  soFar: Timed[];
};

async function timed(server: ZenroServer, path: string): Promise<Timed> {
  const started = performance.now();
  const response = await fetch(`${server.origin}${path}`, {
    headers: { Authorization: `Bearer ${server.token}` },
    signal: AbortSignal.timeout(30_000),
  });
  const text = await response.text();
  const ms = performance.now() - started;

  if (!response.ok) {
    throw new Error(`GET ${path}: HTTP ${response.status}: ${text.slice(0, 200)}`);
  }

  return { ms, bytes: Buffer.byteLength(text), body: JSON.parse(text) };
}

async function many(server: ZenroServer, path: string, reads: number): Promise<Timed[]> {
  const out: Timed[] = [];

  for (let read = 0; read < reads; read += 1) {
    out.push(await timed(server, path));
  }

  return out;
}

function lastRun(rows: Timed): string {
  const turns = (rows.body as { turns?: { run_id: string }[] }).turns ?? [];
  const last = turns.at(-1);

  if (last === undefined) {
    throw new Error("the chat lists no turns");
  }

  return last.run_id;
}

type Listed = { files: { path: string }[]; tree: string };

function patchPath(chat: string, run: string, list: Listed, file: string): string {
  const query = new URLSearchParams({ to: "now", path: file, tree: list.tree });

  return `/v1/conversations/${chat}/turn-diffs/${run}/patch?${query}`;
}

/* real edits: a block of lines per file, so patches are multi-line like an agent's */
function editBlock(path: string): string {
  return Array.from(
    { length: EDIT_LINES },
    (_, at) => `// edit ${at} made to ${path} in one turn\n`,
  ).join("");
}

/* every patch once; proves the list's files all have a multi-line patch behind them */
async function allPatches(
  server: ZenroServer,
  chat: string,
  run: string,
  list: Listed,
): Promise<{ bytes: number; lines: number }> {
  let bytes = 0;
  let lines = 0;

  for (const { path } of list.files) {
    const read = await timed(server, patchPath(chat, run, list, path));
    const text = (read.body as { patch: { text: string } }).patch.text;

    bytes += read.bytes;
    lines += text.split("\n").length - 1;
  }

  return { bytes, lines };
}

/* S22: stored rows, a 200-file turn read, and "so far" on the big repo */
export async function runTurnDiffs(
  artifacts: Artifacts,
  sizes: { files: number; turns: number; reads: number },
): Promise<TurnDiffsResult> {
  return withHomeRepo(sizes.files, (repo, paths) =>
    withDataDir(async (data) => {
      const log: string[] = [];
      const server = await startZenro(artifacts, data, log);

      try {
        const chat = await openChat(server, repo);
        const base = `/v1/conversations/${chat}`;

        await playTurns(server, chat, log, paths, sizes.turns, (path, turn) =>
          appendFile(join(repo, path), `// turn ${turn}\n`),
        );
        const rows = await many(server, `${base}/turn-diffs`, sizes.reads);
        const run = lastRun(rows[0] as Timed);
        await appendFile(join(repo, paths[0] ?? ""), "// so far\n");

        const soFar = await many(server, `${base}/turn-diffs/${run}?to=now`, sizes.reads);

        await Promise.all(
          paths
            .slice(0, BIG_TURN_FILES)
            .map((path) => appendFile(join(repo, path), editBlock(path))),
        );

        /* edits land between turns, so a 200-file read is the span since the last start */
        const bigTurn = await many(server, `${base}/turn-diffs/${run}?to=now`, sizes.reads);

        const list = bigTurn[0]?.body as Listed;
        const first = list.files[0]?.path ?? "";
        const firstPatch = await many(server, patchPath(chat, run, list, first), sizes.reads);
        const patches = await allPatches(server, chat, run, list);

        if (list.files.length < BIG_TURN_FILES || patches.lines < list.files.length * EDIT_LINES) {
          throw new Error(
            `S22 needs ${BIG_TURN_FILES} multi-line patches, got ${list.files.length} files and ${patches.lines} lines`,
          );
        }

        return {
          files: sizes.files,
          turns: sizes.turns,
          rows,
          bigTurn,
          firstPatch,
          bigTurnPatchBytes: patches.bytes,
          bigTurnPatchLines: patches.lines,
          soFar,
        };
      } finally {
        await server.stop();
      }
    }),
  );
}
