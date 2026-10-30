import { spawn, type ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";

import type { MarkhorServer } from "./markhor-client.ts";

const START_TIMEOUT_MS = 30_000;
const OPEN_URL = /^http:\/\/(127\.0\.0\.1:\d+)\/#token=([0-9a-f]+)$/;

export type FakeMarkhor = { server: MarkhorServer; stop(): Promise<void> };

function exited(child: ChildProcess, ms: number): Promise<boolean> {
  if (child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve(true);
  }

  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(false), ms);

    child.once("exit", () => {
      clearTimeout(timer);
      resolve(true);
    });
  });
}

/* fake harness only; HOME scopes every project path */
export async function startFakeMarkhor(markhorRoot: string, home: string): Promise<FakeMarkhor> {
  const binary = join(markhorRoot, "target/release/markhor");

  if (!existsSync(binary)) {
    throw new Error(`missing ${binary}; run: cargo build --release -p markhor-server`);
  }

  await mkdir(join(home, "projects"), { recursive: true });

  const args = ["serve", "--harness", "fake", "--bind", "127.0.0.1:0"];
  const child = spawn(binary, [...args, "--data-dir", join(home, "markhor-data")], {
    stdio: ["ignore", "pipe", "pipe"],
    env: { ...process.env, HOME: home, RUST_LOG: "warn" },
  });
  let stderr = "";

  child.stderr.on("data", (chunk: Buffer) => {
    stderr = (stderr + chunk.toString()).slice(-4_000);
  });

  const stop = async () => {
    child.kill("SIGTERM");

    if (!(await exited(child, 15_000))) {
      child.kill("SIGKILL");
    }
  };
  const ready = new Promise<MarkhorServer>((resolve, reject) => {
    const timer = setTimeout(
      () => reject(new Error(`markhor did not start: ${stderr}`)),
      START_TIMEOUT_MS,
    );

    createInterface({ input: child.stdout }).on("line", (line) => {
      const match = OPEN_URL.exec(line.trim());

      if (match?.[1] && match[2]) {
        clearTimeout(timer);
        resolve({ origin: `http://${match[1]}`, token: match[2] });
      }
    });
    child.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`markhor exited with ${code}: ${stderr}`));
    });
  });

  try {
    return { server: await ready, stop };
  } catch (error) {
    await stop();
    throw error;
  }
}
