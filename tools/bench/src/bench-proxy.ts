import { connect, createServer, type Socket } from "node:net";

import type { ZenroServer } from "./bench-server.ts";

/* Chromium offline mode keeps open streams; this cuts them */
export type CutProxy = {
  server: ZenroServer;
  cut(): void;
  restore(): void;
  close(): Promise<void>;
};

export async function startCutProxy(upstream: ZenroServer): Promise<CutProxy> {
  const target = new URL(upstream.origin);
  const sockets = new Set<Socket>();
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

    sockets.add(client);
    sockets.add(server);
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

  return {
    server: { ...upstream, origin: `http://127.0.0.1:${address.port}` },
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
