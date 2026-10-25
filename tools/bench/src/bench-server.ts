import { execFile, spawn, type ChildProcess } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import type { Readable } from "node:stream";
import { promisify } from "node:util";

import { withDataDir } from "./bench-data-dir.ts";

const run = promisify(execFile);
const START_TIMEOUT_MS = 30_000;
const STOP_TIMEOUT_MS = 15_000;
const OPEN_URL = /^http:\/\/(127\.0\.0\.1:\d+)\/#token=([0-9a-f]+)$/;

export type ZenroServer = {
  origin: string;
  token: string;
  pid: number;
  stop(): Promise<void>;
};

export type Artifacts = { zenro: string; seed: string; sessions: string; webDir: string };

export function findArtifacts(root: string): Artifacts {
  const artifacts = {
    zenro: join(root, "target/release/zenro"),
    seed: join(root, "target/release/examples/seed-history"),
    sessions: join(root, "target/release/examples/bench-sessions"),
    webDir: join(root, "apps/web/dist"),
  };
  const missing = Object.values(artifacts).filter((path) => !existsSync(path));

  if (missing.length > 0) {
    throw new Error(
      `missing ${missing.join(", ")}; run: cargo build --release -p zenro-server --bin zenro ` +
        "--example seed-history --example bench-sessions && (cd apps/web && pnpm install && pnpm build)",
    );
  }

  return artifacts;
}

/* returns the seeded conversation ids */
export async function seedHistory(
  artifacts: Artifacts,
  dataDir: string,
  messages: number,
  conversations: number,
): Promise<string[]> {
  const args = ["--data-dir", dataDir, "--messages", String(messages)];
  const { stdout } = await run(
    artifacts.seed,
    [...args, "--conversations", String(conversations)],
    {
      timeout: 600_000,
    },
  );
  const ids = stdout.trim().split(": ").at(-1)?.split(",") ?? [];

  if (ids.length !== conversations) {
    throw new Error(`seed-history printed no ids: ${stdout}`);
  }

  return ids;
}

function waitForExit(child: ChildProcess, timeoutMs: number): Promise<boolean> {
  if (child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve(true);
  }

  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(false), timeoutMs);

    child.once("exit", () => {
      clearTimeout(timer);
      resolve(true);
    });
  });
}

function readOpenUrl(
  child: ChildProcess,
  stdout: Readable,
  stderrTail: () => string,
): Promise<[string, string]> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      reject(new Error(`zenro did not print its URL in ${START_TIMEOUT_MS} ms: ${stderrTail()}`));
    }, START_TIMEOUT_MS);
    const lines = createInterface({ input: stdout });

    lines.on("line", (line) => {
      const match = OPEN_URL.exec(line.trim());

      if (match?.[1] && match[2]) {
        clearTimeout(timer);
        resolve([`http://${match[1]}`, match[2]]);
      }
    });
    child.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`zenro exited with ${code} before serving: ${stderrTail()}`));
    });
  });
}

/* logLines: info-level stderr lines, kept as they come */
export async function startZenro(
  artifacts: Artifacts,
  dataDir: string,
  logLines: string[] | null = null,
): Promise<ZenroServer> {
  const args = ["serve", "--harness", "fake", "--bind", "127.0.0.1:0"];
  const level = logLines === null ? "warn" : "info";
  const child = spawn(
    artifacts.zenro,
    [...args, "--data-dir", dataDir, "--web-dir", artifacts.webDir],
    { stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, RUST_LOG: level } },
  );
  let stderr = "";

  child.stderr.on("data", (chunk: Buffer) => {
    stderr = (stderr + chunk.toString()).slice(-4_000);
  });

  if (logLines !== null) {
    createInterface({ input: child.stderr }).on("line", (line) => logLines.push(line));
  }

  const stop = async (): Promise<void> => {
    child.kill("SIGTERM");

    if (!(await waitForExit(child, STOP_TIMEOUT_MS))) {
      child.kill("SIGKILL");
      await waitForExit(child, STOP_TIMEOUT_MS);
    }
  };

  try {
    const [origin, token] = await readOpenUrl(child, child.stdout, () => stderr);

    return { origin, token, pid: child.pid ?? -1, stop };
  } catch (error) {
    await stop();
    throw error;
  }
}

/* on dir, else a fresh one; stopped after use */
export async function withServer<T>(
  artifacts: Artifacts,
  use: (server: ZenroServer) => Promise<T>,
  dir: string | null = null,
): Promise<T> {
  if (dir === null) {
    return withDataDir((fresh) => withServer(artifacts, use, fresh));
  }

  const server = await startZenro(artifacts, dir);

  try {
    return await use(server);
  } finally {
    await server.stop();
  }
}

/* resident set size in KiB, from ps */
export async function sampleRssKib(pid: number): Promise<number> {
  const { stdout } = await run("ps", ["-o", "rss=", "-p", String(pid)]);
  const kib = Number(stdout.trim());

  if (!Number.isFinite(kib) || kib <= 0) {
    throw new Error(`ps returned no RSS for pid ${pid}: ${stdout}`);
  }

  return kib;
}

export type RssSampler = { stop(): number[] };

export function sampleRssEvery(pid: number, intervalMs: number): RssSampler {
  const samples: number[] = [];
  const timer = setInterval(() => {
    sampleRssKib(pid).then(
      (kib) => samples.push(kib),
      (error: unknown) => console.error("bench: RSS sample failed", error),
    );
  }, intervalMs);

  return {
    stop() {
      clearInterval(timer);
      return samples;
    },
  };
}
