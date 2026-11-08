import { chatOfStagingKey } from "./staging/staging-key.ts";
import type { Prepared } from "./attachment-prepare.ts";
import type { Tile, TileState } from "./attachment-tile.ts";
import { uploadAttachment, type UploadDeps } from "./attachment-upload.ts";

type Tracked = { conversationId: string; cancelled: boolean };

type TileHooks = {
  update(patch: Partial<Tile>): void;
  finish(ok: boolean, state?: TileState): void;
};

/* one staged upload, reported on its tile */
export async function uploadStagedTile(
  deps: UploadDeps,
  entry: Tracked | undefined,
  prepared: Prepared,
  tile: TileHooks,
): Promise<void> {
  if (!entry || entry.cancelled) {
    return tile.finish(false);
  }

  const end = await uploadAttachment(
    deps,
    {
      conversationId: chatOfStagingKey(entry.conversationId),
      body: prepared.body,
      blob: prepared.blob,
    },
    {
      cancelled: () => entry.cancelled,
      progress: (sent) => tile.update({ state: { kind: "uploading", sent } }),
      waiting: (reason) => tile.update({ state: { kind: "waiting", reason } }),
    },
  );

  if (end.kind === "failed") {
    const id = prepared.body.attachment_id;

    console.warn("markhor: attachment upload failed", { id, reason: end.reason });
    return tile.finish(false, { kind: "failed", reason: end.reason });
  }

  tile.finish(end.kind === "ready", end.kind === "ready" ? { kind: "ready" } : undefined);
}
