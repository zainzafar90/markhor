import { execFile } from "node:child_process";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { sendText, waitIdle } from "./bench-api.ts";
import { randomFile, uploadFile } from "./bench-attachment-api.ts";
import { call } from "./bench-api.ts";
import type { MoveSizes } from "./bench-sizes-move.ts";
import type { Artifacts, MarkhorServer } from "./bench-server.ts";
import { field } from "./scenario-rewind-read.ts";

const run = promisify(execFile);
const MIB = 1024 * 1024;
const TURN_TIMEOUT_MS = 60_000;

/* the peer mints a token for the hub; the hub learns the peer's address and that token */
export async function pairPeer(
  artifacts: Artifacts,
  hubDir: string,
  name: string,
  peerDir: string,
  peer: MarkhorServer,
): Promise<void> {
  const minted = await run(artifacts.markhor, ["device", "add", "hub", "--data-dir", peerDir]);
  const folder = await mkdtemp(join(tmpdir(), "markhor-bench-token-"));

  try {
    const file = join(folder, `${name}.token`);

    await writeFile(file, minted.stdout.trim(), { mode: 0o600 });
    await run(artifacts.markhor, [
      "peer",
      "add",
      name,
      peer.origin,
      "--token-file",
      file,
      "--data-dir",
      hubDir,
    ]);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

/* the files ride in messages, one each, so the chat holds them as sent */
export async function sendFiles(
  server: MarkhorServer,
  chat: string,
  sizes: MoveSizes,
): Promise<void> {
  for (let index = 0; index < sizes.files; index += 1) {
    const file = randomFile(`bench-${index}.bin`, sizes.fileMib * MIB);
    const id = await uploadFile(server, chat, file);

    await sendText(server, chat, `see bench-${index}.bin`, [id]);
    await waitIdle(server, [chat], TURN_TIMEOUT_MS, "a turn with a file to end");
  }
}

export type MoveView = { state: string; reason: string | null; target: string };

export async function readView(hub: MarkhorServer, transfer: string): Promise<MoveView> {
  const view = await call(hub, "GET", `/v1/transfers/${transfer}`);
  const state = field(view, "state");
  const reason = field(view, "reason");
  const target = field(view, "target_conversation_id");

  if (typeof state !== "string" || typeof target !== "string") {
    throw new Error(`the move view is malformed: ${JSON.stringify(view).slice(0, 200)}`);
  }

  return { state, reason: typeof reason === "string" ? reason : null, target };
}
