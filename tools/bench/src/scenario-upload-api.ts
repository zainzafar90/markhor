import { createConversation, sendText } from "./bench-api.ts";
import { pngFile, randomFile, uploadFile } from "./bench-attachment-api.ts";
import { sampleRssEvery, sampleRssKib, type ZenroServer } from "./bench-server.ts";

const MIB = 1024 * 1024;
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

async function timeRaw(server: ZenroServer, conversation: string): Promise<number[]> {
  const rawMs: number[] = [];

  for (let run = 0; run < RAW_RUNS; run += 1) {
    const file = randomFile(`raw-${run}.bin`, 10 * MIB);
    const started = performance.now();

    await uploadFile(server, conversation, file);
    rawMs.push(performance.now() - started);
  }

  return rawMs;
}

async function timeSends(server: ZenroServer, conversation: string): Promise<number[]> {
  const sendAckMs: number[] = [];

  for (let sample = 0; sample < SEND_SAMPLES; sample += 1) {
    const ids: string[] = [];

    for (let image = 0; image < IMAGES_PER_SEND; image += 1) {
      ids.push(await uploadFile(server, conversation, pngFile(`shot-${image}.png`, IMAGE_BYTES)));
    }

    const started = performance.now();

    await sendText(server, conversation, `Look at these ${sample}`, ids);
    sendAckMs.push(performance.now() - started);
  }

  return sendAckMs;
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
