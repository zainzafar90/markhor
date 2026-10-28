import { draftKeyServer, type DraftPort } from "../file-editor/file-editor-draft.ts";
import type { StorageLike } from "../send/send-record.ts";
import { belongsToOrigin, type SnapshotPort } from "../sync/snapshot-cache.ts";
import type { IdbAccess } from "../ui/browser-idb-open.ts";
import { serverKeys } from "./server-data-keys.ts";

export type ForgetResult = { kind: "forgotten" } | { kind: "partial"; reason: string };

export type ForgetStores = {
  storage: StorageLike;
  snapshots: IdbAccess<SnapshotPort>;
  drafts: IdbAccess<DraftPort>;
  /* chats the app knew the server owned */
  chats: readonly string[];
};

type Step = { problem: string | null; chats: string[] };

const NOTHING: Step = { problem: null, chats: [] };

function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : "unknown error";
}

/* snapshot keys are scope, bar, chat */
function chatOfSnapshot(meta: { key: string; scope: string }): string {
  return meta.key.slice(meta.scope.length + 1);
}

async function forgetSnapshots(origin: string, access: IdbAccess<SnapshotPort>): Promise<Step> {
  if (access.kind === "absent") {
    return NOTHING;
  }

  if (access.kind === "blocked") {
    return { problem: access.reason, chats: [] };
  }

  try {
    const mine = (await access.port.readMeta()).filter((meta) => belongsToOrigin(meta, origin));

    await access.port.remove(mine.map((meta) => meta.key));
    return { problem: null, chats: mine.map(chatOfSnapshot) };
  } catch (error) {
    return { problem: reasonOf(error), chats: [] };
  }
}

async function forgetEditorDrafts(
  origin: string,
  access: IdbAccess<DraftPort>,
): Promise<string | null> {
  if (access.kind === "absent") {
    return null;
  }

  if (access.kind === "blocked") {
    return access.reason;
  }

  try {
    const mine = (await access.port.keys()).filter((key) => draftKeyServer(key) === origin);

    await Promise.all(mine.map((key) => access.port.remove(key)));
    return null;
  } catch (error) {
    return reasonOf(error);
  }
}

function allKeys(storage: StorageLike): string[] {
  const keys: string[] = [];

  for (let index = 0; index < storage.length; index += 1) {
    const key = storage.key(index);

    if (key !== null) {
      keys.push(key);
    }
  }

  return keys;
}

function forgetKeys(origin: string, storage: StorageLike, chats: readonly string[]): string | null {
  let problem: string | null = null;

  for (const key of serverKeys(allKeys(storage), origin, chats)) {
    try {
      storage.removeItem(key);
    } catch (error) {
      problem ??= reasonOf(error);
    }
  }

  return problem;
}

export async function forgetServerData(
  origin: string,
  stores: ForgetStores,
): Promise<ForgetResult> {
  const snapshots = await forgetSnapshots(origin, stores.snapshots);
  const keys = forgetKeys(origin, stores.storage, [...stores.chats, ...snapshots.chats]);
  const editor = await forgetEditorDrafts(origin, stores.drafts);
  const problem = snapshots.problem ?? keys ?? editor;

  return problem === null ? { kind: "forgotten" } : { kind: "partial", reason: problem };
}
