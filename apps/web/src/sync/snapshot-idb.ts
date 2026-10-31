import type { BlockPage } from "../contract/run/block-contract.ts";
import { accessIdb, openIdb, type IdbAccess } from "../ui/browser-idb-open.ts";
import { isSnapshotMeta, type SnapshotMeta, type SnapshotPort } from "./snapshot-cache.ts";

const DB_NAME = "markhor-snapshots";
const DB_VERSION = 1;
const PAGES = "pages";
const META = "meta";

function request<T>(pending: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    pending.addEventListener("success", () => resolve(pending.result));
    pending.addEventListener("error", () => reject(pending.error));
  });
}

function committed(transaction: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.addEventListener("complete", () => resolve());
    transaction.addEventListener("error", () => reject(transaction.error));
    transaction.addEventListener("abort", () => reject(transaction.error));
  });
}

function portFor(db: IDBDatabase): SnapshotPort {
  const both = (): IDBTransaction => db.transaction([PAGES, META], "readwrite");

  return {
    readPage: (key) => request<unknown>(db.transaction(PAGES).objectStore(PAGES).get(key)),
    async readMeta() {
      const values = await request<unknown[]>(db.transaction(META).objectStore(META).getAll());

      return values.filter(isSnapshotMeta);
    },
    write(meta: SnapshotMeta, page: BlockPage) {
      const transaction = both();

      transaction.objectStore(PAGES).put(page, meta.key);
      transaction.objectStore(META).put(meta, meta.key);
      return committed(transaction);
    },
    async remove(keys) {
      if (keys.length === 0) {
        return;
      }

      const transaction = both();

      for (const key of keys) {
        transaction.objectStore(PAGES).delete(key);
        transaction.objectStore(META).delete(key);
      }

      await committed(transaction);
    },
    clear() {
      const transaction = both();

      transaction.objectStore(PAGES).clear();
      transaction.objectStore(META).clear();
      return committed(transaction);
    },
  };
}

function unavailable(reason: unknown): null {
  console.info("markhor: no snapshot cache, opening chats from the server", reason);
  return null;
}

function upgrade(db: IDBDatabase): void {
  db.createObjectStore(PAGES);
  db.createObjectStore(META);
}

/* null when IndexedDB is missing or refused (private mode) */
export function openSnapshotPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<SnapshotPort | null> {
  return openIdb({ factory, name: DB_NAME, version: DB_VERSION, upgrade, portFor, unavailable });
}

/* blocked may hold data; absent holds none */
export function accessSnapshotPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<IdbAccess<SnapshotPort>> {
  return accessIdb({ factory, name: DB_NAME, version: DB_VERSION, upgrade, portFor });
}
