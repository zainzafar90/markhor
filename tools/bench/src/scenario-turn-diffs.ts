import { appendFile } from "node:fs/promises";
import { join } from "node:path";

import { withDataDir } from "./bench-data-dir.ts";
import { startZenro, type ZenroServer } from "./bench-server.ts";
import { openChat, playTurns, withHomeRepo } from "./scenario-checkpoints.ts";
import type { Artifacts } from "./bench-server.ts";

export const BIG_TURN_FILES = 200;

export type Timed = { ms: number; bytes: number; body: unknown };

export type TurnDiffsResult = {
  files: number;
  turns: number;
  rows: Timed[];
  bigTurn: Timed[];
  /* the same replies with every patch cut out */
  bigTurnListBytes: number;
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

function listBytes(diff: Timed): number {
  const reply = diff.body as { files: Record<string, unknown>[] };
  const bare = { ...reply, files: reply.files.map(({ patch: _patch, ...rest }) => rest) };

  return Buffer.byteLength(JSON.stringify(bare));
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
            .map((path) => appendFile(join(repo, path), "// many files\n")),
        );

        /* edits land between turns, so a 200-file read is the span since the last start */
        const bigTurn = await many(server, `${base}/turn-diffs/${run}?to=now`, sizes.reads);

        return {
          files: sizes.files,
          turns: sizes.turns,
          rows,
          bigTurn,
          bigTurnListBytes: listBytes(bigTurn[0] as Timed),
          soFar,
        };
      } finally {
        await server.stop();
      }
    }),
  );
}
