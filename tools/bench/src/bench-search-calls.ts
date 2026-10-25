import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { call, uuidV7 } from "./bench-api.ts";
import { RARE } from "./bench-search-repo.ts";
import type { ZenroServer } from "./bench-server.ts";
import { sleep } from "./bench-stats.ts";

const run = promisify(execFile);
const SETTLE_AFTER_ABORT_MS = 400;
const READY_POLL_MS = 50;
const READY_TIMEOUT_MS = 180_000;

export type Answer = {
  ms: number;
  bytes: number;
  capped: boolean;
  partial: boolean;
  indexing: boolean;
  files: number;
};

export async function openChat(server: ZenroServer, repo: string): Promise<string> {
  const project = uuidV7();
  const chat = uuidV7();

  await call(server, "POST", "/v1/projects/open", {
    project_id: project,
    path: repo,
    default_harness: "fake",
  });
  await call(server, "POST", "/v1/conversations", {
    conversation_id: chat,
    project_id: project,
    mode: "in_folder",
  });

  return chat;
}

function searchUrl(server: ZenroServer, chat: string, query: string): string {
  return `${server.origin}/v1/conversations/${chat}/project-search?${new URLSearchParams({ q: query })}`;
}

export async function search(server: ZenroServer, chat: string, query: string): Promise<Answer> {
  const started = performance.now();
  const response = await fetch(searchUrl(server, chat, query), {
    headers: { Authorization: `Bearer ${server.token}` },
    signal: AbortSignal.timeout(20_000),
  });
  const text = await response.text();
  const elapsed = performance.now() - started;

  if (!response.ok) {
    throw new Error(`project search ${query}: HTTP ${response.status}: ${text.slice(0, 300)}`);
  }

  const body = JSON.parse(text) as {
    files: unknown[];
    capped: boolean;
    partial: boolean;
    indexing: boolean;
  };

  return {
    ms: elapsed,
    bytes: Buffer.byteLength(text),
    capped: body.capped,
    partial: body.partial,
    indexing: body.indexing,
    files: body.files.length,
  };
}

function warmState(reply: unknown): string {
  if (typeof reply === "object" && reply !== null && "state" in reply) {
    return String(reply.state);
  }

  throw new Error("the warm reply has no state");
}

/* polls the warm call until the folder's index is built; resolves at that moment */
export async function untilIndexed(server: ZenroServer, chat: string): Promise<number> {
  const deadline = performance.now() + READY_TIMEOUT_MS;

  while (performance.now() < deadline) {
    const reply = await call(server, "POST", `/v1/conversations/${chat}/project-search/warm`, {});

    if (warmState(reply) === "ready") {
      return performance.now();
    }

    await sleep(READY_POLL_MS);
  }

  throw new Error("the project search index was not ready in time");
}

/* children of the server whose command line says git */
async function gitChildren(pid: number): Promise<number> {
  try {
    const { stdout } = await run("pgrep", ["-P", String(pid), "-l"]);

    return stdout.split("\n").filter((line) => line.includes("git")).length;
  } catch {
    return 0;
  }
}

/* abort a scan that is already running, then count git left behind */
export async function abortedSearches(
  server: ZenroServer,
  chat: string,
  times: number,
  abortAfterMs: number,
): Promise<number> {
  let orphans = 0;

  for (let at = 0; at < times; at += 1) {
    const controller = new AbortController();
    const pending = fetch(searchUrl(server, chat, `${RARE}-never-${at}`), {
      headers: { Authorization: `Bearer ${server.token}` },
      signal: controller.signal,
    }).catch(() => null);

    await sleep(abortAfterMs);
    controller.abort();
    await pending;
    await sleep(SETTLE_AFTER_ABORT_MS);
    orphans += await gitChildren(server.pid);
  }

  return orphans;
}

/* CPU seconds the process has used, from ps (M:SS.ss or H:MM:SS) */
export async function cpuMs(pid: number): Promise<number> {
  const { stdout } = await run("ps", ["-o", "cputime=", "-p", String(pid)]);
  const parts = stdout.trim().split(":").map(Number);

  if (parts.length === 0 || parts.some((part) => !Number.isFinite(part))) {
    throw new Error(`ps returned no CPU time for pid ${pid}: ${stdout}`);
  }

  return parts.reduce((total, part) => total * 60 + part, 0) * 1000;
}
