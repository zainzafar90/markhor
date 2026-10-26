import { appendFile } from "node:fs/promises";
import { join } from "node:path";

import { call, sendText, uuidV7 } from "./bench-api.ts";
import { openRepoChat } from "./bench-project-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { seedHistory, withServer, type Artifacts } from "./bench-server.ts";
import { timed, waitUntil } from "./bench-stats.ts";
import { parseCaptures, withHomeRepo } from "./scenario-checkpoints.ts";
import { retrySamples } from "./scenario-retry.ts";
import type { RewindSizes } from "./bench-sizes-rewind.ts";
import { field, lastOrdinal, runIdle, userBlocks } from "./scenario-rewind-read.ts";

const TURN_TIMEOUT_MS = 120_000;

export type RewindResult = {
  turns: number;
  rewindChatMs: number[];
  undoChatMs: number[];
  forkBlocks: number;
  forkMs: number[];
  changedFiles: number;
  rewindFilesMs: number[];
  undoFilesMs: number[];
  retryMs: number[];
};

/* chat only on a seeded chat: fold to the first turn, then undo it */
async function chatSamples(
  artifacts: Artifacts,
  sizes: RewindSizes,
): Promise<Pick<RewindResult, "turns" | "rewindChatMs" | "undoChatMs">> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.turns * 2, 1, ["--rewindable"]);

    return withServer(
      artifacts,
      async (server) => {
        const blocks = await userBlocks(server, chat);
        const rewindChatMs: number[] = [];
        const undoChatMs: number[] = [];

        for (let sample = 0; sample < sizes.samples; sample += 1) {
          const id = uuidV7();
          const target = blocks[sample % 2 === 0 ? 0 : Math.floor(blocks.length / 2)] ?? "";
          const expected = await lastOrdinal(server, chat);
          const body = { command_id: id, block_id: target, expected };

          rewindChatMs.push(
            await timed(() => call(server, "POST", `/v1/conversations/${chat}/rewind`, body)),
          );
          undoChatMs.push(
            await timed(() =>
              call(server, "POST", `/v1/conversations/${chat}/rewind/${id}/undo`, {}),
            ),
          );
        }

        return { turns: sizes.turns, rewindChatMs, undoChatMs };
      },
      data,
    );
  });
}

async function forkSamples(
  artifacts: Artifacts,
  sizes: RewindSizes,
): Promise<Pick<RewindResult, "forkBlocks" | "forkMs">> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.forkBlocks, 1, ["--rewindable"]);

    return withServer(
      artifacts,
      async (server) => {
        const last = (await userBlocks(server, chat)).at(-1) ?? "";
        const forkMs: number[] = [];

        for (let sample = 0; sample < sizes.forkSamples; sample += 1) {
          const body = { conversation_id: uuidV7(), block_id: last };

          forkMs.push(
            await timed(() => call(server, "POST", `/v1/conversations/${chat}/fork`, body)),
          );
        }

        return { forkBlocks: sizes.forkBlocks, forkMs };
      },
      data,
    );
  });
}

/* a turn that changes many files, then a rewind that puts them all back */
async function fileSamples(
  artifacts: Artifacts,
  sizes: RewindSizes,
): Promise<Pick<RewindResult, "changedFiles" | "rewindFilesMs" | "undoFilesMs">> {
  return withHomeRepo(sizes.repoFiles, (repo, paths) => {
    const log: string[] = [];

    return withServer(
      artifacts,
      async (server) => {
        const chat = await openRepoChat(server, repo);
        const rewindFilesMs: number[] = [];
        const undoFilesMs: number[] = [];

        for (let sample = 0; sample < sizes.fileSamples; sample += 1) {
          const touched = paths.slice(
            sample * sizes.changedFiles,
            (sample + 1) * sizes.changedFiles,
          );

          const seen = (kind: string) =>
            parseCaptures(log).filter((each) => each.kind === kind).length;

          /* the edit lands while the agent streams, so the turn owns it */
          await sendText(server, chat, `turn ${sample} [fake:stream=2@20]`);
          await waitUntil(
            async () => seen("Start") > sample,
            TURN_TIMEOUT_MS,
            "the start checkpoint",
          );
          await Promise.all(touched.map((path) => appendFile(join(repo, path), `// ${sample}\n`)));
          await waitUntil(async () => seen("End") > sample, TURN_TIMEOUT_MS, "the end checkpoint");
          /* a turn is rewindable only once its run settles */
          await waitUntil(() => runIdle(server, chat), TURN_TIMEOUT_MS, "the turn to end");

          const block = (await userBlocks(server, chat)).at(-1) ?? "";
          const shown = await call(server, "POST", `/v1/conversations/${chat}/rewind-preview`, {
            block_id: block,
          });
          const files = field(field(shown, "files"), "files");
          const picked = (Array.isArray(files) ? files : []).map((file) => ({
            path: String(field(file, "path")),
            identity: String(field(file, "identity")),
          }));
          const id = uuidV7();
          const expected = await lastOrdinal(server, chat);
          const body = { command_id: id, block_id: block, expected, files: picked };

          rewindFilesMs.push(
            await timed(() => call(server, "POST", `/v1/conversations/${chat}/rewind`, body)),
          );
          undoFilesMs.push(
            await timed(() =>
              call(server, "POST", `/v1/conversations/${chat}/rewind/${id}/undo`, {}),
            ),
          );
        }

        return { changedFiles: sizes.changedFiles, rewindFilesMs, undoFilesMs };
      },
      null,
      {},
      log,
    );
  });
}

/* S20: rewind, retry and fork on the server; the paint leg is not measured here */
export async function runRewind(artifacts: Artifacts, sizes: RewindSizes): Promise<RewindResult> {
  const chat = await chatSamples(artifacts, sizes);
  const fork = await forkSamples(artifacts, sizes);
  const files = await fileSamples(artifacts, sizes);
  const retryMs = await retrySamples(artifacts, sizes);

  return { ...chat, ...fork, ...files, retryMs };
}
