import { openIdb } from "../ui/browser-idb-open.ts";
import type { Draft, DraftPort } from "./file-editor-draft.ts";

const DB_NAME = "zenro-file-drafts";
const STORE = "drafts";

function isDraft(value: unknown): value is Draft {
  return (
    typeof value === "object" &&
    value !== null &&
    "text" in value &&
    typeof value.text === "string" &&
    "baseHash" in value &&
    typeof value.baseHash === "string" &&
    "savedAt" in value &&
    typeof value.savedAt === "number"
  );
}

function settled(pending: IDBRequest): Promise<unknown> {
  return new Promise((resolve, reject) => {
    pending.addEventListener("success", () => resolve(pending.result));
    pending.addEventListener("error", () => reject(pending.error));
  });
}

function portFor(db: IDBDatabase): DraftPort {
  const store = (mode: IDBTransactionMode): IDBObjectStore =>
    db.transaction(STORE, mode).objectStore(STORE);

  return {
    async read(key) {
      const value = await settled(store("readonly").get(key));

      return isDraft(value) ? value : null;
    },
    async write(key, draft) {
      await settled(store("readwrite").put(draft, key));
    },
    async remove(key) {
      await settled(store("readwrite").delete(key));
    },
  };
}

function unavailable(reason: unknown): null {
  console.info("zenro: no unsaved-text copy on this device", reason);

  return null;
}

/* null when IndexedDB is unavailable */
export function openDraftPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<DraftPort | null> {
  return openIdb({
    factory,
    name: DB_NAME,
    version: 1,
    upgrade: (db) => db.createObjectStore(STORE),
    portFor,
    unavailable,
  });
}
