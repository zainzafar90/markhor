import { execFile } from "node:child_process";
import { randomBytes } from "node:crypto";
import { appendFile, mkdtemp, rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { call, sendText, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { makeRepo } from "./bench-repo.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import { startZenro, type Artifacts, type ZenroServer } from "./bench-server.ts";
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

const run = promisify(execFile);
const GIT_TIMEOUT_MS = 600_000;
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
  const repo = await mkdtemp(join(homedir(), ".zenro-bench-"));

  try {
    console.log(`bench: S19 writing a ${files.toLocaleString("en")}-file repo`);

    const paths = await makeRepo(repo, files);
    const identity = ["-c", "user.name=bench", "-c", "user.email=bench@zenro.invalid"];

    await run("git", ["-C", repo, ...identity, "commit", "-q", "-m", "init"], {
      timeout: GIT_TIMEOUT_MS,
    });

    return await use(repo, paths);
  } finally {
    await rm(repo, { recursive: true, force: true });
  }
}

export async function openChat(server: ZenroServer, repo: string): Promise<string> {
  const project = uuidV7();
  const chat = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });
  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

export type Edit = (path: string, turn: number) => Promise<void>;

/* turns one after another; edits land between turns, as a person's would */
export async function playTurns(
  server: ZenroServer,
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
  return withHomeRepo(files, (repo, paths) =>
    withDataDir(async (data) => {
      const log: string[] = [];
      const server = await startZenro(artifacts, data, log);

      try {
        const chat = await openChat(server, repo);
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
      } finally {
        await server.stop();
      }
    }),
  );
}

/* S19 growth: every turn rewrites five 20 KiB files with fresh bytes */
async function growthRun(artifacts: Artifacts, files: number, turns: number): Promise<GrowthRun> {
  return withHomeRepo(files, (repo, paths) =>
    withDataDir(async (data) => {
      const log: string[] = [];
      const server = await startZenro(artifacts, data, log);

      try {
        const chat = await openChat(server, repo);

        console.log(`bench: S19 growth over ${turns} turns of ${FILES_PER_TURN} files`);
        await playTurns(server, chat, log, paths, turns, (path) =>
          writeFile(join(repo, path), randomBytes(GROWTH_FILE_BYTES).toString("base64")),
        );

        const size = await storeSize(join(data, "checkpoints"));

        return { turns, apparentBytes: size.apparent, blockBytes: size.blocks };
      } finally {
        await server.stop();
      }
    }),
  );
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
