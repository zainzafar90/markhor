import type { ImageJob, ImageResult } from "./attachment-image-protocol.ts";

/* 12 MP HEIC can take seconds on phones */
const JOB_TIMEOUT_MS = 30_000;

type Waiting = { resolve(result: ImageResult): void; timer: ReturnType<typeof setTimeout> };

let worker: Worker | null = null;

let chain: Promise<unknown> = Promise.resolve();

let nextId = 1;

const waiting = new Map<number, Waiting>();

function settle(result: ImageResult): void {
  const entry = waiting.get(result.id);

  if (entry) {
    clearTimeout(entry.timer);
    waiting.delete(result.id);
    entry.resolve(result);
  }
}

function failAll(reason: string): void {
  worker?.terminate();
  worker = null;
  [...waiting.keys()].forEach((id) => settle({ id, ok: false, reason }));
}

function spawn(): Worker {
  const next = new Worker(new URL("./attachment-image.worker.ts", import.meta.url), {
    type: "module",
  });

  next.addEventListener("message", (event: MessageEvent<ImageResult>) => settle(event.data));
  next.addEventListener("error", (event) => {
    event.preventDefault();
    console.error("markhor: image worker crashed", event.message);
    failAll("The image worker stopped. Try adding the file again.");
  });
  return next;
}

function run(blob: Blob, heic: boolean, maxBytes: number | null): Promise<ImageResult> {
  if (typeof Worker === "undefined" || typeof OffscreenCanvas === "undefined") {
    const reason = heic
      ? "This browser cannot convert HEIC photos. Export it as JPEG and add it again."
      : "This browser cannot process images.";

    return Promise.resolve({ id: 0, ok: false, reason });
  }

  worker ??= spawn();

  const job: ImageJob = { id: nextId, blob, heic, maxBytes };
  const target = worker;

  nextId += 1;

  return new Promise((resolve) => {
    const timer = setTimeout(() => failAll("Processing the image took too long."), JOB_TIMEOUT_MS);

    waiting.set(job.id, { resolve, timer });
    target.postMessage(job, { transfer: [] });
  });
}

/* one image in memory at a time */
export function processImage(blob: Blob, heic: boolean): Promise<ImageResult> {
  const next = chain.then(() => run(blob, heic, null));

  chain = next.catch(() => undefined);
  return next;
}

export function shrinkImage(blob: Blob, maxBytes: number): Promise<ImageResult> {
  const next = chain.then(() => run(blob, false, maxBytes));

  chain = next.catch(() => undefined);
  return next;
}
