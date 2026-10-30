import { randomBytes } from "node:crypto";
import { appendFile, mkdtemp, rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

import { sendText } from "./bench-api.ts";
import { openRepoChat } from "./bench-project-api.ts";
import { makeRepo } from "./bench-repo.ts";
import { gitIn } from "./bench-world.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import { withServer, type Artifacts, type MarkhorServer } from "./bench-server.ts";
import { waitUntil } from "./bench-stats.ts";
import {
  footprint,
  parseCaptures,
  storeSize,
  type Capture,
  type Footprint,
} from "./checkpoint-measure.ts";

export { parseCaptures };
export type { Capture, Footprint };

const TURN_TIMEOUT_MS = 120_000;
const FILES_PER_TURN = 5;
const GROWTH_FILE_BYTES = 15 * 1024;
export type SnapshotRun = {
  files: number;
  starts: Capture[];
  ends: Capture[];
  gitBefore: Footprint;
  gitAfter: Footprint;
  rssGrowthKib: number;
};

export type GrowthRun = { turns: number; apparentBytes: number; blockBytes: number };

export type CheckpointsResult = { small: SnapshotRun; large: SnapshotRun; growth: GrowthRun };

export type CheckpointSizes = {
  smallFiles: number;
  largeFiles: number;
  snapshotTurns: number;
  growthTurns: number;
};

/* the server only opens folders under HOME */
export async function withHomeRepo<T>(
  files: number,
  use: (repo: string, paths: string[]) => Promise<T>,
): Promise<T> {
  const repo = await mkdtemp(join(homedir(), ".markhor-bench-"));

  try {
    console.log(`bench: S19 writing a ${files.toLocaleString("en")}-file repo`);

    const paths = await makeRepo(repo, files);
    await gitIn(repo, ["commit", "-q", "-m", "init"]);

    return await use(repo, paths);
  } finally {
    await rm(repo, { recursive: true, force: true });
  }
}

export type Edit = (path: string, turn: number) => Promise<void>;

/* turns one after another; edits land between turns, as a person's would */
export async function playTurns(
  server: MarkhorServer,
  chat: string,
  log: string[],
  paths: readonly string[],
  turns: number,
  edit: Edit,
): Promise<void> {
  const stride = Math.max(1, Math.floor(paths.length / (turns * FILES_PER_TURN)));

  for (let turn = 0; turn < turns; turn += 1) {
    const picked = Array.from({ length: FILES_PER_TURN }, (_, at) => {
      return paths[((turn * FILES_PER_TURN + at) * stride) % paths.length] ?? "";
    });

    await Promise.all(picked.map((path) => edit(path, turn)));
    await sendText(server, chat, `turn ${turn}`);
    await waitUntil(
      async () => parseCaptures(log).filter((capture) => capture.kind === "End").length > turn,
      TURN_TIMEOUT_MS,
      `the end checkpoint of turn ${turn}`,
    );
  }
}

async function snapshotRun(
  artifacts: Artifacts,
  files: number,
  turns: number,
): Promise<SnapshotRun> {
  return withHomeRepo(files, (repo, paths) => {
    const log: string[] = [];

    return withServer(
      artifacts,
      async (server) => {
        const chat = await openRepoChat(server, repo);
        const gitBefore = await footprint(join(repo, ".git"));
        const before = await sampleRssKib(server.pid);
        const sampler = sampleRssEvery(server.pid, 10);

        console.log(`bench: S19 ${turns} turns on ${files.toLocaleString("en")} files`);
        await playTurns(server, chat, log, paths, turns, (path, turn) =>
          appendFile(join(repo, path), `// turn ${turn}\n`),
        );

        const peak = Math.max(before, ...sampler.stop());
        const captures = parseCaptures(log);

        return {
          files,
          starts: captures.filter((capture) => capture.kind === "Start"),
          ends: captures.filter((capture) => capture.kind === "End"),
          gitBefore,
          gitAfter: await footprint(join(repo, ".git")),
          rssGrowthKib: peak - before,
        };
      },
      null,
      {},
      log,
    );
  });
}

/* S19 growth: every turn rewrites five 20 KiB files with fresh bytes */
async function growthRun(artifacts: Artifacts, files: number, turns: number): Promise<GrowthRun> {
  return withHomeRepo(files, (repo, paths) => {
    const log: string[] = [];

    return withServer(
      artifacts,
      async (server, data) => {
        const chat = await openRepoChat(server, repo);

        console.log(`bench: S19 growth over ${turns} turns of ${FILES_PER_TURN} files`);
        await playTurns(server, chat, log, paths, turns, (path) =>
          writeFile(join(repo, path), randomBytes(GROWTH_FILE_BYTES).toString("base64")),
        );

        const size = await storeSize(join(data, "checkpoints"));

        return { turns, apparentBytes: size.apparent, blockBytes: size.blocks };
      },
      null,
      {},
      log,
    );
  });
}

/* S19: the added start and end time, git-dir and store growth, RSS */
export async function runCheckpoints(
  artifacts: Artifacts,
  sizes: CheckpointSizes,
): Promise<CheckpointsResult> {
  const small = await snapshotRun(artifacts, sizes.smallFiles, sizes.snapshotTurns);
  const large = await snapshotRun(artifacts, sizes.largeFiles, sizes.snapshotTurns);
  const growth = await growthRun(artifacts, sizes.smallFiles, sizes.growthTurns);

  return { small, large, growth };
}
