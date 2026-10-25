type Received = { at: number; bytes: number; url: string };

export type ByteMeter = {
  /* response bytes received in [from, to] */
  bytesBetween(from: number, to: number): number;
  urlsBetween(from: number, to: number): string[];
  /* bytes of responses whose URL has part */
  bytesFor(part: string, from: number, to: number): number;
};

export type ByteLog = ByteMeter & { note(bytes: number, url: string): void };

export function createByteLog(): ByteLog {
  const received: Received[] = [];
  const within = (from: number, to: number): Received[] =>
    received.filter((entry) => entry.at >= from && entry.at <= to);
  const sum = (entries: readonly Received[]): number =>
    entries.reduce((total, entry) => total + entry.bytes, 0);

  return {
    note(bytes, url) {
      received.push({ at: Date.now(), bytes, url });
    },
    bytesBetween: (from, to) => sum(within(from, to)),
    urlsBetween: (from, to) => [...new Set(within(from, to).map((entry) => entry.url))],
    bytesFor: (part, from, to) => sum(within(from, to).filter((entry) => entry.url.includes(part))),
  };
}

const REQUEST_LINE = /^[A-Z]+ (\S+) HTTP\/1\.[01]\r\n/;

/* ponytail: assumes no pipelining, browsers send one request at a time */
export function requestPath(chunk: Buffer): string | null {
  return REQUEST_LINE.exec(chunk.toString("latin1", 0, 2048))?.[1] ?? null;
}
