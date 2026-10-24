import type { BlockPage } from "../contract/block-contract.ts";
import { isSnapshotMeta, type SnapshotMeta, type SnapshotPort } from "./snapshot-cache.ts";

const DB_NAME = "zenro-snapshots";
const DB_VERSION = 1;
const PAGES = "pages";
const META = "meta";
const OPEN_TIMEOUT_MS = 2_000;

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
  console.info("zenro: no snapshot cache, opening chats from the server", reason);
  return null;
}

/* null when IndexedDB is missing or refused (private mode) */
export function openSnapshotPort(
  factory: IDBFactory | undefined = globalThis.indexedDB,
): Promise<SnapshotPort | null> {
  if (factory === undefined) {
    return Promise.resolve(unavailable("indexedDB is undefined"));
  }

  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(unavailable("open timed out")), OPEN_TIMEOUT_MS);
    const settle = (port: SnapshotPort | null): void => {
      clearTimeout(timer);
      resolve(port);
    };

    try {
      const open = factory.open(DB_NAME, DB_VERSION);

      open.addEventListener("upgradeneeded", () => {
        open.result.createObjectStore(PAGES);
        open.result.createObjectStore(META);
      });
      open.addEventListener("success", () => {
        open.result.addEventListener("versionchange", () => open.result.close());
        settle(portFor(open.result));
      });
      open.addEventListener("error", () => settle(unavailable(open.error)));
    } catch (error) {
      settle(unavailable(error));
    }
  });
}
