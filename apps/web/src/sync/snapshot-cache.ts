import { readBlockPage, type BlockPage } from "../contract/block-contract.ts";
import { parseWith } from "../contract/contract-reader.ts";
import { contentHash } from "../markdown/markdown-cache.ts";
import type { TranscriptSnapshots } from "../transcript/transcript-store-types.ts";

export const SNAPSHOT_LIMIT = 5;

export type SnapshotMeta = {
  key: string;
  scope: string;
  environmentId: string;
  generation: number;
  savedAt: number;
};

/* IndexedDB in the browser, a Map in tests */
export type SnapshotPort = {
  readPage(key: string): Promise<unknown>;
  readMeta(): Promise<SnapshotMeta[]>;
  write(meta: SnapshotMeta, page: BlockPage): Promise<void>;
  remove(keys: readonly string[]): Promise<void>;
  clear(): Promise<void>;
};

export type SnapshotCache = TranscriptSnapshots & {
  retain(environmentId: string, generation: number): Promise<void>;
  clear(): Promise<void>;
};

export type SnapshotCacheOptions = {
  port: Promise<SnapshotPort | null>;
  scope(): string | null;
  now(): number;
  limit?: number;
};

/* per server and token; the token itself is never stored */
export function snapshotScope(origin: string, token: string): string {
  return `${origin}|${contentHash(token)}`;
}

export function isSnapshotMeta(value: unknown): value is SnapshotMeta {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const meta: Partial<Record<keyof SnapshotMeta, unknown>> = value;

  return (
    typeof meta.key === "string" &&
    typeof meta.scope === "string" &&
    typeof meta.environmentId === "string" &&
    typeof meta.generation === "number" &&
    typeof meta.savedAt === "number"
  );
}

/* other scopes, and anything past the newest few */
export function staleSnapshotKeys(
  all: readonly SnapshotMeta[],
  scope: string,
  limit: number,
): string[] {
  const mine = all.filter((meta) => meta.scope === scope).toSorted((a, b) => b.savedAt - a.savedAt);
  const kept = new Set(mine.slice(0, limit).map((meta) => meta.key));

  return all.filter((meta) => !kept.has(meta.key)).map((meta) => meta.key);
}

export function createSnapshotCache(options: SnapshotCacheOptions): SnapshotCache {
  const limit = options.limit ?? SNAPSHOT_LIMIT;
  let writes: Promise<void> = Promise.resolve();

  /* writes run one at a time; failures only log */
  function enqueue(what: string, write: (port: SnapshotPort) => Promise<void>): Promise<void> {
    writes = writes.then(async () => {
      const port = await options.port;

      if (port === null) {
        return;
      }

      try {
        await write(port);
      } catch (error) {
        console.warn(`zenro: snapshot ${what} failed`, error);
      }
    });

    return writes;
  }

  async function read(conversationId: string): Promise<BlockPage | null> {
    const scope = options.scope();
    const port = await options.port;

    if (scope === null || port === null) {
      return null;
    }

    const key = `${scope}|${conversationId}`;

    try {
      const value = await port.readPage(key);

      if (value === undefined) {
        return null;
      }

      const parsed = parseWith(readBlockPage, value);

      if (parsed.ok) {
        return parsed.value;
      }

      console.warn("zenro: dropping an unreadable snapshot", parsed.error);
      void enqueue("drop", (live) => live.remove([key]));
    } catch (error) {
      console.warn("zenro: snapshot read failed", error);
    }

    return null;
  }

  return {
    read,
    save(conversationId, page) {
      const scope = options.scope();

      if (scope === null) {
        return Promise.resolve();
      }

      const meta: SnapshotMeta = {
        key: `${scope}|${conversationId}`,
        scope,
        environmentId: page.environment_id,
        generation: page.journal_generation,
        savedAt: options.now(),
      };

      return enqueue("save", async (port) => {
        await port.write(meta, page);
        await port.remove(staleSnapshotKeys(await port.readMeta(), scope, limit));
      });
    },
    retain(environmentId, generation) {
      return enqueue("prune", async (port) => {
        const stale = (await port.readMeta()).filter(
          (meta) => meta.environmentId !== environmentId || meta.generation !== generation,
        );

        await port.remove(stale.map((meta) => meta.key));
      });
    },
    clear: () => enqueue("clear", (port) => port.clear()),
  };
}
