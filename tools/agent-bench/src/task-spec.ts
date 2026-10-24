import { readFile } from "node:fs/promises";
import { join } from "node:path";

import {
  asObject,
  isObject,
  readNumber,
  readOneOf,
  readOptionalString,
  readString,
  readStrings,
  SpecError,
  type Json,
} from "./spec-read.ts";

export type TaskSource = { kind: "local"; path: string } | { kind: "git"; url: string };

export type TaskSpec = {
  id: string;
  source: TaskSource;
  base: string;
  gold: string;
  heldOut: string[];
  setup: string;
  test: string;
  gradeEnv: Record<string, string>;
  setupTimeoutSeconds: number;
  testTimeoutSeconds: number;
  prompt: string;
  group: string;
  licence: string;
  language: string;
  origin: string;
  cacheKey: string;
};

const TASK_ID = /^[a-z0-9][a-z0-9-]{0,63}$/;
const COMMIT = /^[0-9a-f]{7,40}$/;
const LANGUAGES = ["rust", "typescript", "python", "go"] as const;

function readSource(value: unknown, where: string): TaskSource {
  const source = asObject(value, `${where}.source`);
  const kind = readOneOf(source, "kind", ["local", "git"], `${where}.source`);

  if (kind === "local") {
    return { kind, path: readString(source, "path", `${where}.source`) };
  }

  const url = readString(source, "url", `${where}.source`);

  if (!url.startsWith("https://")) {
    throw new SpecError(`${where}.source.url: only https URLs are cloned`);
  }

  return { kind, url };
}

function readCommit(source: Json, key: string, where: string): string {
  const value = readString(source, key, where);

  if (!COMMIT.test(value)) {
    throw new SpecError(`${where}.${key}: expected a hex commit`);
  }

  return value;
}

function readEnv(value: unknown, where: string): Record<string, string> {
  if (value === undefined) {
    return {};
  }

  if (!isObject(value)) {
    throw new SpecError(`${where}.gradeEnv: expected an object`);
  }

  const env: Record<string, string> = {};

  for (const [key, entry] of Object.entries(value)) {
    if (!/^[A-Z_][A-Z0-9_]*$/.test(key) || typeof entry !== "string") {
      throw new SpecError(`${where}.gradeEnv.${key}: expected NAME: string`);
    }

    env[key] = entry;
  }

  return env;
}

function readHeldOut(source: Json, where: string): string[] {
  const paths = readStrings(source, "heldOut", where);

  if (paths.length === 0 || paths.some((path) => path.startsWith("/") || path.includes(".."))) {
    throw new SpecError(`${where}.heldOut: expected relative paths inside the repo`);
  }

  return paths;
}

export function parseTask(value: unknown, where: string): TaskSpec {
  const task = asObject(value, where);
  const id = readString(task, "id", where);

  if (!TASK_ID.test(id)) {
    throw new SpecError(`${where}.id: expected kebab-case`);
  }

  return {
    id,
    source: readSource(task["source"], where),
    base: readCommit(task, "base", where),
    gold: readCommit(task, "gold", where),
    heldOut: readHeldOut(task, where),
    setup: readString(task, "setup", where),
    test: readString(task, "test", where),
    gradeEnv: readEnv(task["gradeEnv"], where),
    setupTimeoutSeconds: readNumber(task, "setupTimeoutSeconds", where),
    testTimeoutSeconds: readNumber(task, "testTimeoutSeconds", where),
    prompt: readString(task, "prompt", where),
    group: readString(task, "group", where),
    licence: readString(task, "licence", where),
    language: readOneOf(task, "language", LANGUAGES, where),
    origin: readString(task, "origin", where),
    cacheKey: readOptionalString(task, "cacheKey", where) ?? id,
  };
}

export async function loadTask(tasksDir: string, id: string): Promise<TaskSpec> {
  const path = join(tasksDir, `${id}.json`);
  const task = parseTask(JSON.parse(await readFile(path, "utf8")), path);

  if (task.id !== id) {
    throw new SpecError(`${path}: id ${task.id} does not match the file name`);
  }

  return task;
}
