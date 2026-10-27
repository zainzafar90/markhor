import { parseJsonText } from "../contract/contract-reader.ts";
import { keysWithPrefix } from "./keys-with-prefix.ts";

type ReadStorage = Pick<Storage, "getItem">;
type ListStorage = Pick<Storage, "getItem" | "key" | "length">;

export type RecordSpec<T> = {
  prefix: string;
  /* throws a ContractViolation on a shape it does not know */
  read(value: unknown): T;
  /* stored as JSON when absent */
  encode?(record: T): string;
  /* when set, a key must end with ":<id>" under a scope */
  idOf?(record: T): string;
};

export type StoredRecord<T> =
  | { kind: "valid"; key: string; record: T }
  | { kind: "broken"; key: string; raw: string; reason: string };

export type SaveResult = { kind: "saved"; key: string } | { kind: "failed"; error: unknown };

export type RemoveResult = { kind: "removed" } | { kind: "failed"; error: unknown };

const KEY_MISMATCH = "storage key does not match the record";

/* callers whose contract is to throw when storage is full or blocked */
export function keyOrThrow(result: SaveResult): string {
  if (result.kind === "failed") {
    throw result.error;
  }

  return result.key;
}

export function throwIfFailed(result: RemoveResult): void {
  if (result.kind === "failed") {
    throw result.error;
  }
}

function keyMatches<T>(spec: RecordSpec<T>, key: string, record: T): boolean {
  if (spec.idOf === undefined) {
    return true;
  }

  const tail = `:${spec.idOf(record)}`;
  const scope = key.slice(spec.prefix.length, key.length - tail.length);

  return key.endsWith(tail) && scope.length > 0;
}

function stored<T>(spec: RecordSpec<T>, key: string, raw: string): StoredRecord<T> {
  const parsed = parseJsonText(spec.read, raw);

  if (!parsed.ok) {
    return { kind: "broken", key, raw, reason: parsed.error };
  }

  if (!keyMatches(spec, key, parsed.value)) {
    return { kind: "broken", key, raw, reason: KEY_MISMATCH };
  }

  return { kind: "valid", key, record: parsed.value };
}

function keysUnder<T>(spec: RecordSpec<T>, storage: ListStorage, scope: string): string[] {
  return keysWithPrefix(storage, scope === "" ? spec.prefix : `${spec.prefix}${scope}:`);
}

/* one place for the prefix, the shape check and the failure results */
export function createKeyedRecords<T>(spec: RecordSpec<T>) {
  return {
    key: (...parts: string[]): string => spec.prefix + parts.join(":"),
    keys: (storage: ListStorage, scope: string = ""): string[] => keysUnder(spec, storage, scope),
    /* for a value read some other way, such as from memory */
    decode: (key: string, raw: string): StoredRecord<T> => stored(spec, key, raw),
    /* a missing key is null; an unreadable value is broken, never skipped */
    get(storage: ReadStorage, key: string): StoredRecord<T> | null {
      const raw = storage.getItem(key);

      return raw === null ? null : stored(spec, key, raw);
    },
    list(storage: ListStorage, scope: string = ""): StoredRecord<T>[] {
      return keysUnder(spec, storage, scope).map((key) =>
        stored(spec, key, storage.getItem(key) ?? ""),
      );
    },
    save(storage: Pick<Storage, "setItem">, key: string, record: T): SaveResult {
      try {
        storage.setItem(key, spec.encode?.(record) ?? JSON.stringify(record));
      } catch (error) {
        return { kind: "failed", error };
      }

      return { kind: "saved", key };
    },
    remove(storage: Pick<Storage, "removeItem">, key: string): RemoveResult {
      try {
        storage.removeItem(key);
      } catch (error) {
        return { kind: "failed", error };
      }

      return { kind: "removed" };
    },
  };
}
