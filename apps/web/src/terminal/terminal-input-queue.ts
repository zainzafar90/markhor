import type { TerminalInputReply } from "../contract/terminal-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";

export const MAX_WRITE_BYTES = 64 * 1024;
export const MAX_QUEUED_BYTES = 256 * 1024;

export type InputWrite = { seq: number; data: Uint8Array };

/* writes are numbered from 0 per client id; the server types each once */
export type InputQueue = {
  clientId: string;
  nextSeq: number;
  /* total bytes in writes */
  bytes: number;
  writes: readonly InputWrite[];
};

export type Enqueued = { kind: "queued"; queue: InputQueue } | { kind: "full" };

export type Settled =
  | { kind: "continue"; queue: InputQueue }
  | { kind: "restarted"; queue: InputQueue };

export function createInputQueue(clientId: string = uuidV7()): InputQueue {
  return { clientId, nextSeq: 0, bytes: 0, writes: [] };
}

export function enqueueInput(queue: InputQueue, bytes: Uint8Array): Enqueued {
  if (queue.bytes + bytes.length > MAX_QUEUED_BYTES) {
    return { kind: "full" };
  }

  const writes = [...queue.writes];
  let nextSeq = queue.nextSeq;

  for (let at = 0; at < bytes.length; at += MAX_WRITE_BYTES) {
    writes.push({ seq: nextSeq, data: bytes.slice(at, at + MAX_WRITE_BYTES) });
    nextSeq += 1;
  }

  return {
    kind: "queued",
    queue: { ...queue, nextSeq, bytes: queue.bytes + bytes.length, writes },
  };
}

/* the same write stays first until the server acknowledges it */
export function nextWrite(queue: InputQueue): InputWrite | null {
  return queue.writes[0] ?? null;
}

function restart(queue: InputQueue): InputQueue {
  const writes = queue.writes.map((write, at) => ({ seq: at, data: write.data }));

  return { clientId: uuidV7(), nextSeq: writes.length, bytes: queue.bytes, writes };
}

export function settleReply(
  queue: InputQueue,
  reply: Pick<TerminalInputReply, "applied" | "next_seq">,
): Settled {
  const first = queue.writes[0];
  const lostPlace = first !== undefined && reply.next_seq < first.seq;

  if (lostPlace || reply.next_seq > queue.nextSeq) {
    return { kind: "restarted", queue: restart(queue) };
  }

  const writes = queue.writes.filter((write) => write.seq >= reply.next_seq);
  const dropped = queue.writes.length - writes.length;

  if (dropped === 0) {
    return { kind: "continue", queue };
  }

  const kept = queue.bytes - sizeOf(queue.writes.slice(0, dropped));

  return { kind: "continue", queue: coalesce({ ...queue, bytes: kept, writes }) };
}

function sizeOf(writes: readonly InputWrite[]): number {
  return writes.reduce((total, write) => total + write.data.length, 0);
}

/* after an ack nothing left was sent yet, so it may merge and renumber */
function coalesce(queue: InputQueue): InputQueue {
  const first = queue.writes[0];

  if (first === undefined || queue.writes.length < 2) {
    return queue;
  }

  const joined = new Uint8Array(queue.bytes);
  let at = 0;

  for (const write of queue.writes) {
    joined.set(write.data, at);
    at += write.data.length;
  }

  const writes: InputWrite[] = [];

  for (let from = 0; from < joined.length; from += MAX_WRITE_BYTES) {
    writes.push({
      seq: first.seq + writes.length,
      data: joined.slice(from, from + MAX_WRITE_BYTES),
    });
  }

  return { ...queue, nextSeq: first.seq + writes.length, writes };
}
