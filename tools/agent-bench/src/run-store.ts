import { randomUUID } from "node:crypto";
import { mkdir, readdir, readFile, rename, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

import { runFolder, type RunKey } from "./bench-ids.ts";
import type { MarkhorEvent } from "./markhor-event.ts";
import { parseMarkhorEvent } from "./markhor-event.ts";
import { parseRunState } from "./run-state-read.ts";
import type { RunState } from "./run-state.ts";

export type BenchPaths = { work: string; plan: string };

export function planDir(paths: BenchPaths): string {
  return join(paths.work, paths.plan);
}

export function runDir(paths: BenchPaths, key: RunKey): string {
  return join(planDir(paths), "runs", runFolder(key));
}

export async function writeAtomic(path: string, content: string | Buffer): Promise<void> {
  const temp = `${path}.${randomUUID()}.tmp`;

  await mkdir(dirname(path), { recursive: true });
  await writeFile(temp, content);
  await rename(temp, path);
}

export async function saveState(dir: string, state: RunState): Promise<void> {
  await writeAtomic(join(dir, "state.json"), `${JSON.stringify(state, null, 2)}\n`);
}

function isMissing(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "ENOENT";
}

export async function readTextIfExists(path: string): Promise<string | null> {
  try {
    return await readFile(path, "utf8");
  } catch (error) {
    if (isMissing(error)) {
      return null;
    }

    throw error;
  }
}

export async function loadState(dir: string): Promise<RunState | null> {
  const path = join(dir, "state.json");
  const text = await readTextIfExists(path);

  return text === null ? null : parseRunState(JSON.parse(text), path);
}

export async function saveEvents(dir: string, role: string, events: MarkhorEvent[]): Promise<void> {
  const lines = events.map((event) => JSON.stringify(event)).join("\n");

  await writeAtomic(join(dir, `events-${role}.jsonl`), lines === "" ? "" : `${lines}\n`);
}

export async function loadEvents(dir: string, role: string): Promise<MarkhorEvent[]> {
  const path = join(dir, `events-${role}.jsonl`);
  const text = await readTextIfExists(path);

  if (text === null) {
    return [];
  }

  return text
    .split("\n")
    .filter((line) => line !== "")
    .map((line, index) => parseMarkhorEvent(JSON.parse(line), `${path}:${index + 1}`));
}

export type StoredRun = { state: RunState; events: Record<string, MarkhorEvent[]> };

export async function loadAllRuns(paths: BenchPaths): Promise<StoredRun[]> {
  const root = join(planDir(paths), "runs");
  let folders: string[];

  try {
    folders = (await readdir(root)).toSorted();
  } catch (error) {
    if (isMissing(error)) {
      return [];
    }

    throw error;
  }

  const runs: StoredRun[] = [];

  for (const folder of folders) {
    const state = await loadState(join(root, folder));

    if (state === null) {
      continue;
    }

    const events: Record<string, MarkhorEvent[]> = {};

    for (const chat of state.chats) {
      events[chat.role] = await loadEvents(join(root, folder), chat.role);
    }

    runs.push({ state, events });
  }

  return runs;
}
