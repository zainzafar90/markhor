import type { Reader } from "./contract-reader.ts";

/* a newer server's value reads as the fallback */
export function readOneOfOr<T extends string, F extends string>(
  reader: Reader,
  key: string,
  values: readonly T[],
  fallback: F,
): T | F {
  const text = reader.str(key);

  return values.find((candidate) => candidate === text) ?? fallback;
}

export function readNullableOneOfOr<T extends string, F extends string>(
  reader: Reader,
  key: string,
  values: readonly T[],
  fallback: F,
): T | F | null {
  const value = reader.raw(key);

  return value === null || value === undefined ? null : readOneOfOr(reader, key, values, fallback);
}
