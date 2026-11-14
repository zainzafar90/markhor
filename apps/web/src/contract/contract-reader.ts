/* unknownType: a well-formed tag this build does not know */
export type Parsed<T> =
  | { ok: true; value: T }
  | { ok: false; error: string; unknownType?: string };

export class ContractViolation extends Error {}

export class UnknownTag extends ContractViolation {
  readonly tag: string;

  constructor(message: string, tag: string) {
    super(message);
    this.tag = tag;
  }
}

export type Reader = {
  path: string;
  raw(key: string): unknown;
  str(key: string): string;
  nullableStr(key: string): string | null;
  uint(key: string): number;
  nullableUint(key: string): number | null;
  nullableNumber(key: string): number | null;
  bool(key: string): boolean;
  nullableBool(key: string): boolean | null;
  oneOf<T extends string>(key: string, values: readonly T[]): T;
  nullableOneOf<T extends string>(key: string, values: readonly T[]): T | null;
  list(key: string): unknown[];
};

const UUID_PATTERN = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

export function fail(path: string, message: string): never {
  throw new ContractViolation(`${path}: ${message}`);
}

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function checkKeys(fields: Record<string, unknown>, path: string, keys: readonly string[]): void {
  for (const key of keys) {
    if (!Object.hasOwn(fields, key)) {
      fail(path, `missing field "${key}"`);
    }
  }
}

function asUint(value: unknown, path: string): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) {
    return fail(path, "expected unsigned integer");
  }

  return value;
}

function asNumber(value: unknown, path: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    return fail(path, "expected number");
  }

  return value;
}

function asString(value: unknown, path: string): string {
  if (typeof value !== "string") {
    return fail(path, "expected string");
  }

  return value;
}

function asBool(value: unknown, path: string): boolean {
  if (typeof value !== "boolean") {
    return fail(path, "expected boolean");
  }

  return value;
}

/* unknown fields ignored; newer servers add them */
export function readExact(
  value: unknown,
  path: string,
  keys: readonly string[],
  _optional: readonly string[] = [],
): Reader {
  if (!isRecord(value)) {
    return fail(path, "expected object");
  }

  checkKeys(value, path, keys);

  const at = (key: string): string => `${path}.${key}`;

  return {
    path,
    raw: (key) => value[key],
    str: (key) => asString(value[key], at(key)),
    nullableStr: (key) =>
      value[key] === null || value[key] === undefined ? null : asString(value[key], at(key)),
    uint: (key) => asUint(value[key], at(key)),
    nullableUint: (key) =>
      value[key] === null || value[key] === undefined ? null : asUint(value[key], at(key)),
    nullableNumber: (key) => (value[key] === null ? null : asNumber(value[key], at(key))),
    bool: (key) => asBool(value[key], at(key)),
    nullableBool: (key) =>
      value[key] === null || value[key] === undefined ? null : asBool(value[key], at(key)),
    oneOf: (key, values) => {
      const found = values.find((candidate) => candidate === value[key]);

      return found ?? fail(at(key), `expected one of ${values.join(", ")}`);
    },
    nullableOneOf: (key, values) => {
      if (value[key] === null || value[key] === undefined) {
        return null;
      }

      const found = values.find((candidate) => candidate === value[key]);

      return found ?? fail(at(key), `expected one of ${values.join(", ")}`);
    },
    list: (key) => {
      const item = value[key];

      return Array.isArray(item) ? item : fail(at(key), "expected array");
    },
  };
}

export function readUuid(reader: Reader, key: string): string {
  const value = reader.str(key);

  if (!UUID_PATTERN.test(value)) {
    fail(`${reader.path}.${key}`, "expected lowercase UUID");
  }

  return value;
}

export function readUuidItem(value: unknown, path: string): string {
  if (typeof value !== "string" || !UUID_PATTERN.test(value)) {
    fail(path, "expected lowercase UUID");
  }

  return value;
}

export function readNullableUuid(reader: Reader, key: string): string | null {
  return reader.raw(key) === null ? null : readUuid(reader, key);
}

/* for optional keys: absent reads as null */
export function readOptionalStr(reader: Reader, key: string): string | null {
  return reader.raw(key) === undefined ? null : reader.nullableStr(key);
}

/* an optional flag reads false when absent */
export function readOptionalFlag(reader: Reader, key: string): boolean {
  return reader.raw(key) === undefined ? false : reader.bool(key);
}

export function readOptionalUuid(reader: Reader, key: string): string | null {
  return reader.raw(key) === undefined ? null : readNullableUuid(reader, key);
}

export function readTag(value: unknown, path: string, tag: string): string {
  if (!isRecord(value)) {
    return fail(path, "expected object");
  }

  return asString(value[tag], `${path}.${tag}`);
}

export function parseWith<T>(read: (value: unknown) => T, value: unknown): Parsed<T> {
  try {
    return { ok: true, value: read(value) };
  } catch (error) {
    if (error instanceof UnknownTag) {
      return { ok: false, error: error.message, unknownType: error.tag };
    }

    if (error instanceof ContractViolation) {
      return { ok: false, error: error.message };
    }

    throw error;
  }
}

export function parseJsonText<T>(read: (value: unknown) => T, text: string): Parsed<T> {
  let value: unknown;

  try {
    value = JSON.parse(text);
  } catch {
    return { ok: false, error: "body is not JSON" };
  }

  return parseWith(read, value);
}
