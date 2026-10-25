import { uuidV7 } from "../api/uuid-v7.ts";
import type { StorageLike } from "../send/send-record.ts";
import { removeUnsent, type AttachmentApi } from "./attachment-api.ts";
import { writeStagedDraft } from "./attachment-draft.ts";
import { prepareAttachment, type Prepared } from "./attachment-prepare.ts";
import { checkUploads, restoreTiles, type UploadWait } from "./attachment-staging-restore.ts";
import {
  isSendable,
  pendingTile,
  preparedPatch,
  tileRef,
  type Tile,
  type TileState,
} from "./attachment-tile.ts";
import { uploadAttachment, type UploadDeps } from "./attachment-upload.ts";

export type StagingOptions = {
  api: AttachmentApi;
  clock: UploadDeps["clock"];
  storage: StorageLike;
  /* the environment key: drafts are per server */
  scope: string;
  now(): number;
};

type Entry = { conversationId: string; tile: Tile; cancelled: boolean; done: Promise<boolean> };

export type AttachmentStaging = ReturnType<typeof createAttachmentStaging>;

const EMPTY: readonly Tile[] = [];

/* staged tiles per chat; uploads one at a time */
export function createAttachmentStaging(options: StagingOptions) {
  const entries = new Map<string, Entry>();
  const settle = new Map<string, (ok: boolean) => void>();
  const order = new Map<string, string[]>();
  const shown = new Map<string, readonly Tile[]>();
  const listeners = new Set<() => void>();
  let preparing: Promise<unknown> = Promise.resolve();
  let uploading: Promise<unknown> = Promise.resolve();

  /* show alone: safe inside a render */
  function show(conversationId: string): void {
    const tiles = (order.get(conversationId) ?? []).flatMap((id) => entries.get(id)?.tile ?? []);

    shown.set(conversationId, tiles);
  }

  function publish(conversationId: string): void {
    show(conversationId);
    listeners.forEach((listener) => listener());
  }

  function persist(conversationId: string): void {
    const ready = (shown.get(conversationId) ?? []).filter((tile) => tile.state.kind === "ready");

    writeStagedDraft(options.storage, options.scope, conversationId, ready.map(tileRef));
  }

  function update(id: string, patch: Partial<Tile>): void {
    const entry = entries.get(id);

    if (entry && !entry.cancelled) {
      entry.tile = { ...entry.tile, ...patch };
      publish(entry.conversationId);
    }
  }

  function finish(id: string, ok: boolean, state?: TileState): void {
    const entry = entries.get(id);

    if (state) {
      update(id, { state });
    }

    if (entry) {
      persist(entry.conversationId);
    }

    settle.get(id)?.(ok);
    settle.delete(id);
  }

  function track(conversationId: string, tile: Tile): void {
    const done = new Promise<boolean>((resolve) => settle.set(tile.id, resolve));

    entries.set(tile.id, { conversationId, tile, cancelled: false, done });
    order.set(conversationId, [...(order.get(conversationId) ?? []), tile.id]);
  }

  async function upload(id: string, prepared: Prepared): Promise<void> {
    const entry = entries.get(id);

    if (!entry || entry.cancelled) {
      return finish(id, false);
    }

    const end = await uploadAttachment(
      options,
      { conversationId: entry.conversationId, body: prepared.body, blob: prepared.blob },
      {
        cancelled: () => entry.cancelled,
        progress: (sent) => update(id, { state: { kind: "uploading", sent } }),
        waiting: (reason) => update(id, { state: { kind: "waiting", reason } }),
      },
    );

    if (end.kind === "failed") {
      console.warn("zenro: attachment upload failed", { id, reason: end.reason });
      return finish(id, false, { kind: "failed", reason: end.reason });
    }

    finish(id, end.kind === "ready", end.kind === "ready" ? { kind: "ready" } : undefined);
  }

  async function prepare(id: string, file: File): Promise<void> {
    const entry = entries.get(id);
    const others = (shown.get(entry?.conversationId ?? "") ?? []).filter(
      (tile) => tile.id !== id && isSendable(tile) && tile.state.kind !== "preparing",
    );
    const result = entry?.cancelled
      ? null
      : await prepareAttachment(file, id, others, options.now());

    if (result === null || !result.ok) {
      return finish(id, false, result ? { kind: "refused", reason: result.reason } : undefined);
    }

    update(id, preparedPatch(result.prepared));
    uploading = uploading.then(() => upload(id, result.prepared));
  }

  function forget(id: string): void {
    const entry = entries.get(id);

    if (entry?.tile.preview) {
      URL.revokeObjectURL(entry.tile.preview);
    }

    void entry?.done.then(() => entries.delete(id));
  }

  /* the draft loads on first use of a chat */
  function ensure(conversationId: string): void {
    if (!order.has(conversationId)) {
      order.set(conversationId, []);
      restoreTiles(options, conversationId, { track, show, finish });
    }
  }

  return {
    tiles(conversationId: string): readonly Tile[] {
      ensure(conversationId);
      return shown.get(conversationId) ?? EMPTY;
    },
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    add(conversationId: string, files: readonly File[]): void {
      ensure(conversationId);

      for (const file of files) {
        const id = uuidV7(options.now());

        track(conversationId, pendingTile(id, file));
        preparing = preparing.then(() => prepare(id, file));
      }

      publish(conversationId);
    },
    remove(conversationId: string, id: string): void {
      const entry = entries.get(id);

      if (entry) {
        entry.cancelled = true;
        void removeUnsent(options.api, id, entry.tile.state);
        finish(id, false);
      }

      const kept = (order.get(conversationId) ?? []).filter((each) => each !== id);

      forget(id);
      order.set(conversationId, kept);
      publish(conversationId);
      persist(conversationId);
    },
    /* after send: the outbox owns the ids now */
    take(conversationId: string): Tile[] {
      const taken = [...(shown.get(conversationId) ?? [])];

      taken.forEach((tile) => forget(tile.id));
      order.set(conversationId, []);
      publish(conversationId);
      persist(conversationId);
      return taken;
    },
    wait: (ids: readonly string[]): Promise<UploadWait> => checkUploads(options, entries, ids),
  };
}
