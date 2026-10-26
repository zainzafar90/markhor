import type { TerminalInputReply } from "../contract/terminal-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";

export const MAX_WRITE_BYTES = 64 * 1024;
export const MAX_QUEUED_BYTES = 256 * 1024;

export type InputWrite = { seq: number; data: Uint8Array };

/* writes are numbered from 0 per client id; the server types each once */
export type InputQueue = {
  clientId: string;
  nextSeq: number;
  writes: readonly InputWrite[];
};

export type Enqueued = { kind: "queued"; queue: InputQueue } | { kind: "full" };

export type Settled =
  | { kind: "continue"; queue: InputQueue }
  | { kind: "restarted"; queue: InputQueue };

export function createInputQueue(clientId: string = uuidV7()): InputQueue {
  return { clientId, nextSeq: 0, writes: [] };
}

function queuedBytes(queue: InputQueue): number {
  return queue.writes.reduce((total, write) => total + write.data.length, 0);
}

export function enqueueInput(queue: InputQueue, bytes: Uint8Array): Enqueued {
  if (queuedBytes(queue) + bytes.length > MAX_QUEUED_BYTES) {
    return { kind: "full" };
  }

  const writes = [...queue.writes];
  let nextSeq = queue.nextSeq;

  for (let at = 0; at < bytes.length; at += MAX_WRITE_BYTES) {
    writes.push({ seq: nextSeq, data: bytes.slice(at, at + MAX_WRITE_BYTES) });
    nextSeq += 1;
  }

  return { kind: "queued", queue: { ...queue, nextSeq, writes } };
}

/* the same write stays first until the server acknowledges it */
export function nextWrite(queue: InputQueue): InputWrite | null {
  return queue.writes[0] ?? null;
}

function restart(queue: InputQueue): InputQueue {
  const writes = queue.writes.map((write, at) => ({ seq: at, data: write.data }));

  return { clientId: uuidV7(), nextSeq: writes.length, writes };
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

  return { kind: "continue", queue: { ...queue, writes } };
}
