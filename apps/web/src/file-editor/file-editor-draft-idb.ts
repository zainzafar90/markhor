import { accessIdb, openIdb, type IdbAccess } from "../ui/browser-idb-open.ts";
import type { Draft, DraftPort } from "./file-editor-draft.ts";

const DB_NAME = "markhor-file-drafts";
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
    async keys() {
      const keys = await settled(store("readonly").getAllKeys());

      return Array.isArray(keys) ? keys.filter((key) => typeof key === "string") : [];
    },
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
  console.info("markhor: no unsaved-text copy on this device", reason);

  return null;
}

function upgrade(db: IDBDatabase): void {
  db.createObjectStore(STORE);
}

/* null when IndexedDB is unavailable */
export function openDraftPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<DraftPort | null> {
  return openIdb({ factory, name: DB_NAME, version: 1, upgrade, portFor, unavailable });
}

/* blocked may hold data; absent holds none */
export function accessDraftPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<IdbAccess<DraftPort>> {
  return accessIdb({ factory, name: DB_NAME, version: 1, upgrade, portFor });
}
