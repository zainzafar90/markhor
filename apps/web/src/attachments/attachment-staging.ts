import type { AttachmentRef } from "../contract/workspace/attachment-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { createSubscribers } from "../state/store-subscribers.ts";
import { removeUnsent } from "./attachment-api.ts";
import { saveStagedDraft, writeStagedDraft, type StagedSave } from "./attachment-draft.ts";
import { prepareAttachment, type Prepared } from "./attachment-prepare.ts";
import { forgetEntry, type Entry } from "./staging/staging-entry.ts";
import { readyRefs, settledOthers } from "./staging/staging-tiles.ts";
import { createTileOrder } from "./staging/tile-order.ts";
import { stagingLife, type StagingOptions } from "./attachment-staging-life.ts";
import { checkUploads, restoreTiles, type UploadWait } from "./attachment-staging-restore.ts";
import {
  pendingTile,
  restoredTile,
  preparedPatch,
  type Tile,
  type TileState,
} from "./attachment-tile.ts";
import { uploadStagedTile } from "./attachment-staging-upload.ts";

export type AttachmentStaging = ReturnType<typeof createAttachmentStaging>;

const EMPTY: readonly Tile[] = [];

export function createAttachmentStaging(options: StagingOptions) {
  const entries = new Map<string, Entry>();
  const settle = new Map<string, (ok: boolean) => void>();
  const order = createTileOrder();
  const shown = new Map<string, readonly Tile[]>();
  const subscribers = createSubscribers();
  let preparing: Promise<unknown> = Promise.resolve();
  let uploading: Promise<unknown> = Promise.resolve();
  const life = stagingLife(options.clock);
  const deps = { ...options, clock: life.clock };
  const urls = options.urls ?? URL;

  /* show alone: safe inside a render */
  function show(conversationId: string): void {
    const tiles = order.ids(conversationId).flatMap((id) => entries.get(id)?.tile ?? []);

    shown.set(conversationId, tiles);
  }

  function publish(conversationId: string): void {
    show(conversationId);
    subscribers.notify();
  }

  function persist(conversationId: string): void {
    writeStagedDraft(
      options.storage,
      options.scope,
      conversationId,
      readyRefs(shown.get(conversationId)),
    );
  }

  function update(id: string, patch: Partial<Tile>): void {
    const entry = entries.get(id);

    if (entry && !entry.cancelled && life.alive()) {
      entry.tile = { ...entry.tile, ...patch };
      publish(entry.conversationId);
    }
  }

  function finish(id: string, ok: boolean, state?: TileState): void {
    const entry = entries.get(id);

    if (!life.alive()) {
      return;
    }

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
    order.add(conversationId, tile.id);
  }

  function upload(id: string, prepared: Prepared): Promise<void> {
    return uploadStagedTile(deps, entries.get(id), prepared, {
      update: (patch) => update(id, patch),
      finish: (ok, state) => finish(id, ok, state),
    });
  }

  async function prepare(id: string, file: File): Promise<void> {
    const entry = entries.get(id);
    const others = settledOthers(shown.get(entry?.conversationId ?? ""), id);
    const result = entry?.cancelled
      ? null
      : await (options.prepare ?? prepareAttachment)(file, id, others, options.now());

    if (result === null || !result.ok) {
      return finish(id, false, result ? { kind: "refused", reason: result.reason } : undefined);
    }

    /* the tile may have gone meanwhile */
    const shownNow = order.has(entry?.conversationId ?? "", id);
    const blob = shownNow && !entry?.cancelled && life.alive() ? result.prepared.preview : null;

    update(id, preparedPatch(result.prepared, blob ? urls.createObjectURL(blob) : null));
    uploading = uploading.then(() => upload(id, result.prepared));
  }

  const forget = (id: string): void => forgetEntry(entries, urls, id);

  function ensure(conversationId: string): void {
    if (!order.started(conversationId)) {
      order.start(conversationId);
      restoreTiles(deps, conversationId, { track, show, finish });
    }
  }

  return {
    tiles(conversationId: string): readonly Tile[] {
      ensure(conversationId);
      return shown.get(conversationId) ?? EMPTY;
    },
    subscribe: subscribers.subscribe,
    add(conversationId: string, files: readonly File[]): void {
      ensure(conversationId);

      for (const file of files) {
        const id = uuidV7(options.now());

        track(conversationId, pendingTile(id, file));
        preparing = preparing.then(() => prepare(id, file));
      }

      publish(conversationId);
    },
    /* finished uploads the server already holds */
    adopt(conversationId: string, refs: readonly AttachmentRef[]): StagedSave {
      ensure(conversationId);

      const fresh = refs.filter((ref) => !order.has(conversationId, ref.attachment_id));

      for (const ref of fresh) {
        track(conversationId, restoredTile(ref));
      }

      publish(conversationId);
      fresh.forEach((ref) => finish(ref.attachment_id, true));

      const ready = readyRefs(shown.get(conversationId));

      return saveStagedDraft(options.storage, options.scope, conversationId, ready);
    },
    remove(conversationId: string, id: string): void {
      const entry = entries.get(id);

      if (entry) {
        entry.cancelled = true;
        void removeUnsent(options.api, id, entry.tile.state);
        finish(id, false);
      }

      forget(id);
      order.without(conversationId, [id]);
      publish(conversationId);
      persist(conversationId);
    },
    /* after send: the outbox owns the ids now */
    take(conversationId: string, ids: readonly string[]): Tile[] {
      const taken = (shown.get(conversationId) ?? []).filter((tile) => ids.includes(tile.id));

      taken.forEach((tile) => forget(tile.id));
      order.without(conversationId, ids);
      publish(conversationId);
      persist(conversationId);
      return taken;
    },
    wait: (ids: readonly string[]): Promise<UploadWait> => checkUploads(deps, entries, ids),
    revive(): void {
      life.revive();
    },
    /* uploads stop; the saved draft stays */
    dispose(): void {
      life.end();
      entries.forEach((entry, id) => {
        forget(id);
        entry.cancelled = true;
      });
      subscribers.clear();
    },
  };
}
