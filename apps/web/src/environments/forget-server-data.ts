import { keysWithPrefix } from "../send/keys-with-prefix.ts";
import type { StorageLike } from "../send/send-record.ts";
import type { SnapshotPort } from "../sync/snapshot-cache.ts";

export type ForgetResult = { kind: "forgotten" } | { kind: "partial"; reason: string };

export type ForgetStores = { storage: StorageLike; snapshots: SnapshotPort | null };

/* the bar keeps one port from matching another */
async function forgetSnapshots(origin: string, port: SnapshotPort): Promise<void> {
  const prefix = `${origin}|`;
  const mine = (await port.readMeta()).filter((meta) => meta.scope.startsWith(prefix));

  await port.remove(mine.map((meta) => meta.key));
}

/* drafts, queued sends and cached chats for one server; the token lives in the pairing */
export async function forgetServerData(
  origin: string,
  stores: ForgetStores,
): Promise<ForgetResult> {
  keysWithPrefix(stores.storage, `${origin}|`).forEach((key) => stores.storage.removeItem(key));

  if (stores.snapshots === null) {
    return { kind: "forgotten" };
  }

  try {
    await forgetSnapshots(origin, stores.snapshots);
    return { kind: "forgotten" };
  } catch (error) {
    return { kind: "partial", reason: error instanceof Error ? error.message : "unknown error" };
  }
}
