import { randomFillSync } from "node:crypto";

import { call, uuidV7 } from "./bench-api.ts";
import type { ZenroServer } from "./bench-server.ts";

/* the server's MAX_CHUNK_BYTES */
const CHUNK_BYTES = 4 * 1024 * 1024;
const REQUEST_TIMEOUT_MS = 30_000;
const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

export type UploadFile = {
  name: string;
  mime: string;
  kind: "image" | "file";
  bytes: Uint8Array<ArrayBuffer>;
};

/* the server sniffs only the signature */
export function pngFile(name: string, size: number): UploadFile {
  const bytes = randomFillSync(new Uint8Array(size));

  bytes.set(PNG_SIGNATURE);

  return { name, mime: "image/png", kind: "image", bytes };
}

export function randomFile(name: string, size: number): UploadFile {
  return {
    name,
    mime: "application/octet-stream",
    kind: "file",
    bytes: randomFillSync(new Uint8Array(size)),
  };
}

function readState(reply: unknown): string {
  if (typeof reply === "object" && reply !== null && "state" in reply) {
    return String(reply.state);
  }

  throw new Error(`attachment reply has no state: ${JSON.stringify(reply)}`);
}

async function putChunk(
  server: ZenroServer,
  id: string,
  offset: number,
  chunk: Uint8Array<ArrayBuffer>,
) {
  const response = await fetch(`${server.origin}/v1/attachments/${id}/content?offset=${offset}`, {
    method: "PUT",
    headers: { Authorization: `Bearer ${server.token}` },
    body: chunk,
    signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
  });
  const text = await response.text();

  if (!response.ok) {
    throw new Error(`PUT chunk at ${offset}: HTTP ${response.status}: ${text.slice(0, 300)}`);
  }

  const parsed: unknown = JSON.parse(text);

  return readState(parsed);
}

/* create, then 4 MiB chunks; returns the id once ready */
export async function uploadFile(
  server: ZenroServer,
  conversation: string,
  file: UploadFile,
  afterChunk: () => Promise<void> = async () => {},
): Promise<string> {
  const id = uuidV7();
  const { bytes, ...meta } = file;

  await call(server, "POST", `/v1/conversations/${conversation}/attachments`, {
    attachment_id: id,
    ...meta,
    size: bytes.length,
  });

  let state = "uploading";

  for (let offset = 0; offset < bytes.length; offset += CHUNK_BYTES) {
    state = await putChunk(server, id, offset, bytes.subarray(offset, offset + CHUNK_BYTES));
    await afterChunk();
  }

  if (state !== "ready") {
    throw new Error(`upload ${id} ended ${state}, not ready`);
  }

  return id;
}
