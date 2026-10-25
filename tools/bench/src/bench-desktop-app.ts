import { execFile, spawn, type ChildProcess } from "node:child_process";
import { createInterface } from "node:readline";
import type { Readable } from "node:stream";
import { promisify } from "node:util";

import { sleep } from "./bench-stats.ts";

const run = promisify(execFile);
const LINE_POLL_MS = 200;
const STOP_TIMEOUT_MS = 5_000;

/* stdout lines, awaitable by pattern */
export type LineQueue = {
  lines: string[];
  waitFor(pattern: RegExp, timeoutMs: number, from?: number): Promise<string>;
};

export type DesktopApp = { child: ChildProcess; startedAt: number; out: LineQueue };

export function lineQueue(stream: Readable): LineQueue {
  const waiters: (() => void)[] = [];
  const lines: string[] = [];

  createInterface({ input: stream }).on("line", (line) => {
    lines.push(line);
    waiters.splice(0).forEach((wake) => wake());
  });

  return {
    lines,
    async waitFor(pattern, timeoutMs, from = 0) {
      const deadline = Date.now() + timeoutMs;

      while (Date.now() < deadline) {
        const hit = lines.slice(from).find((line) => pattern.test(line));

        if (hit !== undefined) {
          return hit;
        }

        await Promise.race([new Promise<void>((wake) => waiters.push(wake)), sleep(LINE_POLL_MS)]);
      }

      throw new Error(`no line matching ${pattern} in ${timeoutMs} ms`);
    },
  };
}

/* the number after the = in a line's nth field */
export function fieldOf(line: string, index = 0): number {
  const found = /=([\d.]+)/.exec(line.split(" ")[index] ?? "")?.[1];

  if (found === undefined) {
    throw new Error(`no number in field ${index} of ${JSON.stringify(line)}`);
  }

  return Number(found);
}

export function startApp(binary: string, env: Record<string, string>): DesktopApp {
  const startedAt = Date.now();
  const child = spawn(binary, [], {
    stdio: ["ignore", "pipe", "ignore"],
    env: { ...process.env, ...env },
  });

  return { child, startedAt, out: lineQueue(child.stdout) };
}

export async function stopApp(app: DesktopApp): Promise<void> {
  if (app.child.exitCode !== null) {
    return;
  }

  const exited = new Promise((resolve) => app.child.once("exit", resolve));

  app.child.kill("SIGTERM");
  await Promise.race([exited, sleep(STOP_TIMEOUT_MS)]);
}

export async function appSizeMiB(appPath: string): Promise<number> {
  const { stdout } = await run("du", ["-sk", appPath]);
  const kib = Number(stdout.split("\t")[0]);

  if (!Number.isFinite(kib)) {
    throw new Error(`du printed no size for ${appPath}: ${stdout}`);
  }

  return kib / 1024;
}
