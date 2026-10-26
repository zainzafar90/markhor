import { spawn, type ChildProcess } from "node:child_process";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";

/* a dev server stand-in: small pages, and a WebSocket upgrade that echoes raw bytes */
export const DEV_SOURCE = `
const http = require("node:http");
const crypto = require("node:crypto");
const page = "x".repeat(1024);
const server = http.createServer((request, response) => {
  response.setHeader("content-type", "text/plain");
  response.end(page);
});
server.on("upgrade", (request, socket) => {
  const accept = crypto.createHash("sha1")
    .update(request.headers["sec-websocket-key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11")
    .digest("base64");
  socket.write("HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: " + accept + "\\r\\n\\r\\n");
  socket.on("data", (chunk) => socket.write(chunk));
  socket.on("error", () => socket.destroy());
});
server.listen(0, "127.0.0.1", () => console.log(server.address().port));
`;

export type DevServer = { port: number; pid: number; stop(): Promise<void> };

const START_TIMEOUT_MS = 10_000;

function firstLine(child: ChildProcess): Promise<string> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => reject(new Error("the dev server did not print a port")),
      START_TIMEOUT_MS,
    );

    if (child.stdout === null) {
      reject(new Error("the dev server has no stdout"));
      return;
    }

    createInterface({ input: child.stdout }).once("line", (line) => {
      clearTimeout(timer);
      resolve(line);
    });
    child.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`the dev server exited with ${code} before listening`));
    });
  });
}

/* origin is the ZENRO_ORIGIN marker; none starts an unmarked server */
export async function startDev(dir: string, origin: string | null): Promise<DevServer> {
  const file = join(dir, `dev-${origin ?? "plain"}.cjs`);

  await writeFile(file, DEV_SOURCE);

  const env = { ...process.env };

  delete env["ZENRO_ORIGIN"];

  const child = spawn(process.execPath, [file], {
    stdio: ["ignore", "pipe", "inherit"],
    env: origin === null ? env : { ...env, ZENRO_ORIGIN: origin },
  });
  const port = Number(await firstLine(child));

  if (child.pid === undefined || !Number.isInteger(port)) {
    child.kill("SIGKILL");
    throw new Error("the dev server did not report a pid and a port");
  }

  return {
    port,
    pid: child.pid,
    async stop() {
      child.kill("SIGTERM");
    },
  };
}
