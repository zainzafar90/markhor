import { connect, createServer, type Socket } from "node:net";

import { createByteLog, requestPath, type ByteMeter } from "./bench-byte-meter.ts";
import type { ZenroServer } from "./bench-server.ts";

/* Chromium offline mode keeps open streams; this cuts them */
export type CutProxy = {
  server: ZenroServer;
  /* wire bytes server to browser, any engine */
  meter: ByteMeter;
  cut(): void;
  restore(): void;
  close(): Promise<void>;
};

export async function startCutProxy(upstream: ZenroServer): Promise<CutProxy> {
  const target = new URL(upstream.origin);
  const sockets = new Set<Socket>();
  const log = createByteLog();
  let origin = "";
  let open = true;

  const proxy = createServer((client) => {
    if (!open) {
      client.destroy();
      return;
    }

    const server = connect(Number(target.port), target.hostname);
    const drop = (): void => {
      client.destroy();
      server.destroy();
      sockets.delete(client);
      sockets.delete(server);
    };

    let url = "";

    sockets.add(client);
    sockets.add(server);
    client.on("data", (chunk: Buffer) => {
      const path = requestPath(chunk);

      url = path === null ? url : `${origin}${path}`;
    });
    server.on("data", (chunk: Buffer) => log.note(chunk.byteLength, url));
    client.pipe(server);
    server.pipe(client);
    client.on("error", drop).on("close", drop);
    server.on("error", drop).on("close", drop);
  });

  await new Promise<void>((resolve, reject) => {
    proxy.once("error", reject);
    proxy.listen(0, "127.0.0.1", () => resolve());
  });

  const address = proxy.address();

  if (address === null || typeof address === "string") {
    throw new Error("cut proxy has no TCP address");
  }

  origin = `http://127.0.0.1:${address.port}`;

  return {
    server: { ...upstream, origin },
    meter: log,
    cut() {
      open = false;
      sockets.forEach((socket) => socket.destroy());
      sockets.clear();
    },
    restore() {
      open = true;
    },
    close() {
      open = false;
      sockets.forEach((socket) => socket.destroy());

      return new Promise((resolve) => proxy.close(() => resolve()));
    },
  };
}
