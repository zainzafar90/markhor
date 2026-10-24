import { ARM_IDS } from "./arm-spec.ts";
import type { ChatState, Grade, RunState, Stage, TurnState } from "./run-state.ts";
import {
  asObject,
  readNumber,
  readOneOf,
  readOptionalString,
  readString,
  SpecError,
  type Json,
} from "./spec-read.ts";

const STAGES: readonly Stage[] = ["new", "agent", "patched", "graded", "infra_failed"];
const ENDS = ["completed", "failed", "interrupted"] as const;
const REASONS = ["patch_failed", "tests_failed", "test_timeout"] as const;

function readBoolean(source: Json, key: string, where: string): boolean {
  const value = source[key];

  if (typeof value !== "boolean") {
    throw new SpecError(`${where}.${key}: expected a boolean`);
  }

  return value;
}

function readNullableBoolean(source: Json, key: string, where: string): boolean | null {
  return source[key] === null ? null : readBoolean(source, key, where);
}

function readNullableNumber(source: Json, key: string, where: string): number | null {
  return source[key] === null ? null : readNumber(source, key, where);
}

function readList<T>(source: Json, key: string, where: string, read: (v: unknown, w: string) => T) {
  const value = source[key];

  if (!Array.isArray(value)) {
    throw new SpecError(`${where}.${key}: expected a list`);
  }

  return value.map((item, index) => read(item, `${where}.${key}[${index}]`));
}

function readTurn(value: unknown, where: string): TurnState {
  const turn = asObject(value, where);

  return {
    commandId: readString(turn, "commandId", where),
    text: readString(turn, "text", where),
    sentAtMs: readNumber(turn, "sentAtMs", where),
    runId: readOptionalString(turn, "runId", where),
    interruptId: readOptionalString(turn, "interruptId", where),
    end: turn["end"] === null ? null : readOneOf(turn, "end", ENDS, where),
    capped: readBoolean(turn, "capped", where),
  };
}

function readChat(value: unknown, where: string): ChatState {
  const chat = asObject(value, where);

  return {
    role: readString(chat, "role", where),
    conversationId: readString(chat, "conversationId", where),
    harness: readString(chat, "harness", where),
    projectId: readString(chat, "projectId", where),
    afterSeq: readNumber(chat, "afterSeq", where),
    owned: readBoolean(chat, "owned", where),
    cwd: readOptionalString(chat, "cwd", where),
    worktreeId: readOptionalString(chat, "worktreeId", where),
    baseCommit: readOptionalString(chat, "baseCommit", where),
    subagentsAccepted: readNullableBoolean(chat, "subagentsAccepted", where),
    turns: readList(chat, "turns", where, readTurn),
  };
}

function readGrade(value: unknown, where: string): Grade | null {
  if (value === null) {
    return null;
  }

  const grade = asObject(value, where);
  const kind = readOneOf(grade, "kind", ["accepted", "rejected"], where);
  const testMs = readNumber(grade, "testMs", where);

  if (kind === "accepted") {
    return { kind, testMs };
  }

  return { kind, reason: readOneOf(grade, "reason", REASONS, where), testMs };
}

export function parseRunState(value: unknown, where: string): RunState {
  const state = asObject(value, where);

  return {
    runId: readString(state, "runId", where),
    plan: readString(state, "plan", where),
    task: readString(state, "task", where),
    arm: readOneOf(state, "arm", ARM_IDS, where),
    repeat: readNumber(state, "repeat", where),
    attempt: readNumber(state, "attempt", where),
    stage: readOneOf(state, "stage", STAGES, where),
    agentOverride: readOptionalString(state, "agentOverride", where),
    reviewMode: readOptionalString(state, "reviewMode", where),
    chats: readList(state, "chats", where, readChat),
    patchFiles: readNullableNumber(state, "patchFiles", where),
    grade: readGrade(state["grade"], `${where}.grade`),
    infraError: readOptionalString(state, "infraError", where),
    cleaned: readBoolean(state, "cleaned", where),
    updatedAt: readString(state, "updatedAt", where),
  };
}
