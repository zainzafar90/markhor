import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { AttachmentStatus } from "../contract/workspace/attachment-contract.ts";
import type { StorageLike } from "../send/send-record.ts";
import type { AttachmentApi } from "./attachment-api.ts";
import { readStagedDraft } from "./attachment-draft.ts";
import { restoredTile, type Tile, type TileState } from "./attachment-tile.ts";
import type { UploadDeps } from "./attachment-upload.ts";

export type UploadWait = { kind: "ready" } | { kind: "lost"; ids: string[] };

type Deps = {
  api: Pick<AttachmentApi, "attachmentStatus">;
  clock: UploadDeps["clock"];
  storage: StorageLike;
  scope: string;
};

type Hooks = {
  track(conversationId: string, tile: Tile): void;
  show(conversationId: string): void;
  finish(id: string, ok: boolean, state?: TileState): void;
};

type Live = { tile: Tile; done: Promise<boolean> };

function transient(result: ApiResult<AttachmentStatus>): boolean {
  return result.kind === "unknown" || (result.kind === "rejected" && result.status >= 500);
}

function wait(deps: Deps, ms: number): Promise<void> {
  return new Promise((resolve) => {
    deps.clock.setTimeout(resolve, ms);
  });
}

/* claimed counts: a replay of our own send */
async function serverHas(deps: Deps, id: string): Promise<boolean> {
  for (let attempt = 0; ; attempt += 1) {
    const result = await deps.api.attachmentStatus(id);

    if (result.kind === "ok") {
      return result.value.state !== "uploading";
    }

    if (!transient(result)) {
      return false;
    }

    await wait(deps, backoffDelayMs(attempt));
  }
}

/* the outbox waits here: never sends a lost file */
export async function checkUploads(
  deps: Deps,
  live: ReadonlyMap<string, Live>,
  ids: readonly string[],
): Promise<UploadWait> {
  const lost: string[] = [];

  for (const id of ids) {
    const entry = live.get(id);
    const ok = entry ? await entry.done : await serverHas(deps, id);

    if (!ok) {
      lost.push(id);
    }
  }

  return lost.length === 0 ? { kind: "ready" } : { kind: "lost", ids: lost };
}

async function verify(deps: Deps, hooks: Hooks, id: string): Promise<void> {
  const result = await deps.api.attachmentStatus(id);

  if (result.kind === "ok" && result.value.state === "ready") {
    return hooks.finish(id, true);
  }

  if (transient(result)) {
    return hooks.finish(id, true);
  }

  hooks.finish(id, false, { kind: "lost" });
}

/* finished uploads from the draft; checked with the server */
export function restoreTiles(deps: Deps, conversationId: string, hooks: Hooks): void {
  const refs = readStagedDraft(deps.storage, deps.scope, conversationId);

  for (const ref of refs) {
    hooks.track(conversationId, restoredTile(ref));
  }

  hooks.show(conversationId);
  refs.forEach((ref) => void verify(deps, hooks, ref.attachment_id));
}
