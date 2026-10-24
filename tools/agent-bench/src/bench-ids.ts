import { createHash } from "node:crypto";

export type RunKey = {
  plan: string;
  task: string;
  arm: string;
  repeat: number;
  attempt: number;
};

/* version 7 and RFC 4122 variant bits set */
export function deterministicUuid(parts: readonly string[]): string {
  const digest = createHash("sha256").update(JSON.stringify(parts)).digest();
  const bytes = Uint8Array.from(digest.subarray(0, 16));

  bytes[6] = ((bytes[6] ?? 0) & 0x0f) | 0x70;
  bytes[8] = ((bytes[8] ?? 0) & 0x3f) | 0x80;

  const text = Buffer.from(bytes).toString("hex");

  return `${text.slice(0, 8)}-${text.slice(8, 12)}-${text.slice(12, 16)}-${text.slice(16, 20)}-${text.slice(20)}`;
}

export function runId(key: RunKey): string {
  return deterministicUuid([
    "run",
    key.plan,
    key.task,
    key.arm,
    String(key.repeat),
    String(key.attempt),
  ]);
}

export function chatId(run: string, role: string): string {
  return deterministicUuid([run, role, "conversation"]);
}

export function commandId(run: string, role: string, turn: number, kind: string): string {
  return deterministicUuid([run, role, "command", String(turn), kind]);
}

export function taskProjectId(plan: string, task: string): string {
  return deterministicUuid(["project", plan, task]);
}

export function reviewProjectId(run: string): string {
  return deterministicUuid([run, "review-project"]);
}

/* folder name for a run, stable across restarts */
export function runFolder(key: RunKey): string {
  return `${key.task}--${key.arm}--r${key.repeat}--a${key.attempt}`;
}
