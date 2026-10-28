import type { SyncConnection } from "../sync/sync-session.ts";

export const SILENCE_MS = 1_200;

export const CONFIRM_MS = 2_000;

export const IDLE_MS = 120_000;

export const SPEAK_CAP_SECONDS = 90;

export function voiceOnline(connection: SyncConnection): boolean {
  return connection === "connected";
}

export type ListenVerdict = "continue" | "end-of-speech" | "idle" | "cap";

export function listenVerdict(input: {
  elapsedMs: number;
  quietMs: number;
  heard: boolean;
  silenceMs: number;
}): ListenVerdict {
  if (input.heard && input.quietMs >= input.silenceMs) {
    return "end-of-speech";
  }

  if (input.elapsedMs < IDLE_MS) {
    return "continue";
  }

  return input.heard ? "cap" : "idle";
}
