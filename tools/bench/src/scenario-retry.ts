import { call, sendText, uuidV7 } from "./bench-api.ts";
import { withDataDir } from "./bench-data-dir.ts";
import { seedHistory, withServer, type Artifacts, type ZenroServer } from "./bench-server.ts";
import { waitUntil } from "./bench-stats.ts";
import type { RewindSizes } from "./bench-sizes-rewind.ts";
import { field, lastOrdinal, timed, userBlocks } from "./scenario-rewind-read.ts";

const TURN_TIMEOUT_MS = 120_000;

async function runIdle(server: ZenroServer, chat: string): Promise<boolean> {
  const page = await call(server, "GET", `/v1/conversations/${chat}/blocks`);

  return field(page, "active_run") === undefined;
}

/* S20, retry: rewind the newest turn, then send its text again */
export async function retrySamples(artifacts: Artifacts, sizes: RewindSizes): Promise<number[]> {
  return withDataDir(async (data) => {
    const [chat = ""] = await seedHistory(artifacts, data, sizes.turns * 2, 1, ["--rewindable"]);

    return withServer(
      artifacts,
      async (server) => {
        const retryMs: number[] = [];

        for (let sample = 0; sample < sizes.samples; sample += 1) {
          const before = await userBlocks(server, chat);
          const target = before.at(-1) ?? "";
          const expected = await lastOrdinal(server, chat);
          const body = { command_id: uuidV7(), block_id: target, expected };

          retryMs.push(
            await timed(async () => {
              await call(server, "POST", `/v1/conversations/${chat}/rewind`, body);
              await sendText(server, chat, `retry ${sample}`);
            }),
          );
          await waitUntil(
            async () => (await userBlocks(server, chat)).length > before.length,
            TURN_TIMEOUT_MS,
            "the resent message to appear",
          );
          await waitUntil(() => runIdle(server, chat), TURN_TIMEOUT_MS, "the resent turn to end");
        }

        return retryMs;
      },
      data,
    );
  });
}
