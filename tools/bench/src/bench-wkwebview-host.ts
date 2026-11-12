import { execFile, spawn } from "node:child_process";
import { mkdir, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { promisify } from "node:util";

import { newPid, pidsMatching } from "./bench-engine-memory.ts";
import { sleep } from "./bench-stats.ts";

const run = promisify(execFile);
const REPLY_TIMEOUT_MS = 60_000;
const SPAWN_SETTLE_MS = 3_000;

type Reply = { id: number; ok: boolean; value?: unknown; error?: string };

export type WebviewHost = {
  /* navigation may swap processes; call after load */
  webContentPid(): Promise<number>;
  load(url: string): Promise<void>;
  evaluate<A>(fn: (arg: A) => unknown, arg: A): Promise<unknown>;
  close(): Promise<void>;
};

/* null: not JSON, or not a reply */
function parseReply(line: string): Reply | null {
  let value: unknown;

  try {
    value = JSON.parse(line);
  } catch {
    return null;
  }

  if (typeof value !== "object" || value === null || !("id" in value) || !("ok" in value)) {
    return null;
  }

  const { id, ok } = value;
  const error = "error" in value ? String(value.error) : undefined;

  if (typeof id !== "number" || typeof ok !== "boolean") {
    return null;
  }

  return { id, ok, value: "value" in value ? value.value : undefined, error };
}

/* the system's WebContent processes, not Playwright's */
function systemWebContentPids(): Promise<Set<number>> {
  return pidsMatching(
    (line) => line.includes("com.apple.WebKit.WebContent") && !line.includes("ms-playwright"),
  );
}

async function modifiedMs(path: string): Promise<number | null> {
  try {
    return (await stat(path)).mtimeMs;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      return null;
    }

    throw error;
  }
}

/* rebuilt only when the source is newer */
export async function buildHost(source: string, outDir: string): Promise<string> {
  const binary = join(outDir, "wkwebview-host");
  const built = await modifiedMs(binary);

  if (built !== null && built >= (await stat(source)).mtimeMs) {
    return binary;
  }

  console.log("bench: compiling the WKWebView host");
  await mkdir(outDir, { recursive: true });
  await run("swiftc", ["-O", "-o", binary, source], { timeout: 300_000 });

  return binary;
}

export async function launchHost(
  binary: string,
  initScript: string,
  dir: string,
  offset = 0,
): Promise<WebviewHost> {
  const scriptPath = join(dir, "init-script.js");

  await writeFile(scriptPath, initScript);

  const before = await systemWebContentPids();
  const child = spawn(binary, [scriptPath, String(offset)], { stdio: ["pipe", "pipe", "inherit"] });
  const waiting = new Map<number, (reply: Reply) => void>();
  let next = 1;

  /* id -1 means host could not read command */
  const settle = (reply: Reply): void => {
    const handlers = reply.id === -1 ? [...waiting.values()] : [waiting.get(reply.id)];

    handlers.forEach((handler) => handler?.(reply));

    if (reply.id === -1) {
      waiting.clear();
    } else {
      waiting.delete(reply.id);
    }
  };

  createInterface({ input: child.stdout }).on("line", (line) => {
    const parsed = parseReply(line);

    if (parsed === null) {
      console.error(`bench: WKWebView host printed a non-reply: ${line.slice(0, 200)}`);
      return;
    }

    settle(parsed);
  });
  child.once("exit", (code) => settle({ id: -1, ok: false, error: `host exited with ${code}` }));
  child.stdin.on("error", (error) => console.error("bench: WKWebView host stdin failed", error));

  const send = (command: object): Promise<unknown> => {
    const id = next;

    next += 1;

    return new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(new Error(`host reply ${id} timed out`)),
        REPLY_TIMEOUT_MS,
      );

      waiting.set(id, (reply) => {
        clearTimeout(timer);

        if (reply.ok) {
          resolve(reply.value);
        } else {
          reject(new Error(`WKWebView: ${reply.error ?? "unknown error"}`));
        }
      });
      child.stdin.write(`${JSON.stringify({ id, ...command })}\n`);
    });
  };

  await send({ op: "load", url: "about:blank" });

  return {
    async webContentPid() {
      await sleep(SPAWN_SETTLE_MS);

      return newPid(before, await systemWebContentPids());
    },
    async load(url) {
      await send({ op: "load", url });
    },
    evaluate: (fn, arg) =>
      send({ op: "eval", body: `return await (${fn.toString()})(${JSON.stringify(arg)});` }),
    async close() {
      child.stdin.end();
      child.kill("SIGTERM");
    },
  };
}
