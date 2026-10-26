import type { SseRecord } from "../../../apps/web/src/api/sse-parser.ts";

const TAIL_BYTES = 64;

export type TerminalEvent = {
  kind: "output" | "snapshot" | "ended";
  /* performance.now() when the record was parsed */
  at: number;
  offset: number;
  length: number;
  dropped: boolean;
  /* the last bytes, as latin1 text */
  tail: string;
};

function field(value: unknown, key: string): unknown {
  return typeof value === "object" && value !== null ? Reflect.get(value, key) : undefined;
}

function bytesOf(body: unknown): Buffer {
  const data = field(body, "data");

  if (typeof data !== "string") {
    throw new Error("a terminal event has no data text");
  }

  return Buffer.from(data, "base64");
}

function offsetOf(body: unknown): number {
  const offset = field(body, "offset");

  if (typeof offset !== "number") {
    throw new Error("a terminal event has no offset");
  }

  return offset;
}

/* null for a keep-alive comment; a name the server never sends is an error */
export function decodeTerminalEvent(record: SseRecord, at: number): TerminalEvent | null {
  if (record.kind === "comment") {
    return null;
  }

  const body: unknown = JSON.parse(record.data);

  if (record.event === "ended") {
    return { kind: "ended", at, offset: 0, length: 0, dropped: false, tail: "" };
  }

  if (record.event !== "output" && record.event !== "snapshot") {
    throw new Error(`unknown terminal event ${record.event}`);
  }

  const bytes = bytesOf(body);

  return {
    kind: record.event,
    at,
    offset: offsetOf(body),
    length: bytes.length,
    dropped: field(body, "dropped") === true,
    tail: bytes.subarray(Math.max(0, bytes.length - TAIL_BYTES)).toString("latin1"),
  };
}

/* the longest wait between two arrivals, ms */
export function largestGapMs(arrivals: readonly number[]): number {
  let widest = 0;

  for (let index = 1; index < arrivals.length; index += 1) {
    widest = Math.max(widest, (arrivals[index] ?? 0) - (arrivals[index - 1] ?? 0));
  }

  return widest;
}

/* user plus system ticks from /proc/<pid>/stat; the name may hold spaces */
export function procCpuMs(stat: string, ticksPerSecond: number): number {
  const fields = stat
    .slice(stat.lastIndexOf(")") + 1)
    .trim()
    .split(/\s+/);
  const user = Number(fields[11]);
  const system = Number(fields[12]);

  if (!Number.isFinite(user) || !Number.isFinite(system)) {
    throw new Error("the stat line is too short to hold cpu ticks");
  }

  return ((user + system) / ticksPerSecond) * 1_000;
}
