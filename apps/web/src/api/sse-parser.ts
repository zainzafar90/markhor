export type SseContent =
  | { kind: "message"; id: string | null; event: string; data: string }
  | { kind: "comment"; text: string };

/* the server's reconnect time, in milliseconds */
export type SseRecord = SseContent | { kind: "retry"; ms: number };

type SseParser = {
  feed(chunk: string): SseRecord[];
};

type Pending = { id: string | null; event: string; data: string[] };

function emptyPending(): Pending {
  return { id: null, event: "message", data: [] };
}

function applyField(pending: Pending, line: string): void {
  const colon = line.indexOf(":");
  const field = colon === -1 ? line : line.slice(0, colon);
  const rawValue = colon === -1 ? "" : line.slice(colon + 1);
  const value = rawValue.startsWith(" ") ? rawValue.slice(1) : rawValue;

  if (field === "data") {
    pending.data.push(value);
  }

  if (field === "event") {
    pending.event = value;
  }

  if (field === "id" && !value.includes("\0")) {
    pending.id = value;
  }
}

/* incremental parser per the WHATWG event-stream format */
export function createSseParser(): SseParser {
  let buffer = "";
  let pending = emptyPending();

  function takeLine(records: SseRecord[], line: string): void {
    if (line === "") {
      if (pending.data.length > 0) {
        records.push({
          kind: "message",
          id: pending.id,
          event: pending.event,
          data: pending.data.join("\n"),
        });
      }

      pending = emptyPending();
      return;
    }

    if (line.startsWith(":")) {
      records.push({ kind: "comment", text: line.slice(1).trim() });
      return;
    }

    if (/^retry: ?\d+$/.test(line)) {
      records.push({ kind: "retry", ms: Number(line.slice(line.indexOf(":") + 1)) });
      return;
    }

    applyField(pending, line);
  }

  return {
    feed(chunk) {
      buffer += chunk;

      /* trailing \r may pair with the next \n */
      const holdCarriage = buffer.endsWith("\r");
      const text = holdCarriage ? buffer.slice(0, -1) : buffer;
      const lines = text.split(/\r\n|\r|\n/);
      const rest = lines.pop() ?? "";
      const records: SseRecord[] = [];

      buffer = holdCarriage ? `${rest}\r` : rest;

      for (const line of lines) {
        takeLine(records, line);
      }

      return records;
    },
  };
}
