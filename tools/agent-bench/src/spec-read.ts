export type Json = Record<string, unknown>;

export class SpecError extends Error {}

export function isObject(value: unknown): value is Json {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function asObject(value: unknown, where: string): Json {
  if (!isObject(value)) {
    throw new SpecError(`${where}: expected an object`);
  }

  return value;
}

export function readString(source: Json, key: string, where: string): string {
  const value = source[key];

  if (typeof value !== "string" || value.length === 0) {
    throw new SpecError(`${where}.${key}: expected a non-empty string`);
  }

  return value;
}

export function readOptionalString(source: Json, key: string, where: string): string | null {
  if (source[key] === undefined || source[key] === null) {
    return null;
  }

  return readString(source, key, where);
}

export function readNumber(source: Json, key: string, where: string): number {
  const value = source[key];

  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new SpecError(`${where}.${key}: expected a number`);
  }

  return value;
}

export function readPositiveInt(source: Json, key: string, where: string): number {
  const value = readNumber(source, key, where);

  if (!Number.isInteger(value) || value < 1) {
    throw new SpecError(`${where}.${key}: expected a positive integer`);
  }

  return value;
}

export function readStrings(source: Json, key: string, where: string): string[] {
  const value = source[key];

  if (!Array.isArray(value) || value.some((item) => typeof item !== "string" || item === "")) {
    throw new SpecError(`${where}.${key}: expected a list of non-empty strings`);
  }

  return value.map(String);
}

export function readOneOf<T extends string>(
  source: Json,
  key: string,
  options: readonly T[],
  where: string,
): T {
  const value = readString(source, key, where);
  const match = options.find((option) => option === value);

  if (match === undefined) {
    throw new SpecError(`${where}.${key}: expected one of ${options.join(", ")}`);
  }

  return match;
}

/* null and absent both mean unknown */
export function optionalCount(source: Json, key: string): number | null {
  const value = source[key];

  if (typeof value === "number" && Number.isFinite(value) && value >= 0) {
    return value;
  }

  return null;
}
