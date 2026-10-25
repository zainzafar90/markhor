import { createConversation, sendText } from "./bench-api.ts";
import { pngFile, randomFile, uploadFile } from "./bench-attachment-api.ts";
import { MIB } from "./bench-gate-builders.ts";
import { sampleRssEvery, sampleRssKib } from "./bench-server-rss.ts";
import type { ZenroServer } from "./bench-server.ts";
import { repeat } from "./bench-stats.ts";

const RAW_RUNS = 5;
const SEND_SAMPLES = 20;
const IMAGES_PER_SEND = 3;
const IMAGE_BYTES = MIB;
const BIG_FILE_BYTES = 25 * MIB;
const RSS_EVERY_MS = 10;

export type UploadApiResult = {
  /* 10 MiB: create plus 4 MiB PUTs, to ready */
  rawMs: number[];
  rawBytes: number;
  /* queue_next with 3 ready images → 201 */
  sendAckMs: number[];
  rssBeforeKib: number;
  rssDuringKib: number[];
  bigUploadMs: number;
};

function timeRaw(server: ZenroServer, conversation: string): Promise<number[]> {
  return repeat(RAW_RUNS, async (run) => {
    const file = randomFile(`raw-${run}.bin`, 10 * MIB);
    const started = performance.now();

    await uploadFile(server, conversation, file);

    return performance.now() - started;
  });
}

function timeSends(server: ZenroServer, conversation: string): Promise<number[]> {
  return repeat(SEND_SAMPLES, async (sample) => {
    const ids = await repeat(IMAGES_PER_SEND, (image) =>
      uploadFile(server, conversation, pngFile(`shot-${image}.png`, IMAGE_BYTES)),
    );
    const started = performance.now();

    await sendText(server, conversation, `Look at these ${sample}`, ids);

    return performance.now() - started;
  });
}

/* two 25 MiB files at once; RSS on a timer and per chunk */
async function bigUpload(server: ZenroServer, conversation: string) {
  const files = [randomFile("big-a.bin", BIG_FILE_BYTES), randomFile("big-b.bin", BIG_FILE_BYTES)];
  const rssBeforeKib = await sampleRssKib(server.pid);
  const sampler = sampleRssEvery(server.pid, RSS_EVERY_MS);
  const chunkKib: number[] = [];
  const afterChunk = async (): Promise<void> => {
    chunkKib.push(await sampleRssKib(server.pid));
  };
  const started = performance.now();
  let samples: number[] = [];

  try {
    await Promise.all(files.map((file) => uploadFile(server, conversation, file, afterChunk)));
  } finally {
    samples = sampler.stop();
  }

  const bigUploadMs = performance.now() - started;
  const rssDuringKib = [...samples, ...chunkKib, await sampleRssKib(server.pid)];

  return { rssBeforeKib, rssDuringKib, bigUploadMs };
}

/* S10c raw rate, S10d send ack, upload RSS */
export async function runUploadApi(server: ZenroServer): Promise<UploadApiResult> {
  const conversation = await createConversation(server, "Upload API chat");
  const rawMs = await timeRaw(server, conversation);
  const sendAckMs = await timeSends(server, conversation);
  const big = await bigUpload(server, conversation);

  return { rawMs, rawBytes: 10 * MIB, sendAckMs, ...big };
}
