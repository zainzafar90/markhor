import type { QueryClient } from "@tanstack/react-query";

import type { GitProgress } from "../contract/git/git-action-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { gitProgressKey } from "../environments/env-query-keys.ts";

export type ProgressNote = { progress: GitProgress; seq: number; atMs: number };

/* a started phase this old died with its server */
const STALE_MS = 3 * 60_000;

const PHASE_LABEL: Record<GitProgress["phase"], string> = {
  branch: "Switching branch…",
  commit: "Committing…",
  push: "Pushing…",
  pr: "Opening the PR…",
  merge: "Merging…",
};

/* what to say now; null once the phase ended or went stale */
export function progressLabel(note: ProgressNote | null, nowMs: number): string | null {
  if (note === null || note.progress.state !== "started") {
    return null;
  }

  return nowMs - note.atMs > STALE_MS ? null : PHASE_LABEL[note.progress.phase];
}

/* newest seq wins */
export function applyGitProgress(
  client: QueryClient,
  envKey: string,
  event: Extract<MarkhorEvent, { type: "git.progress" }>,
): void {
  const conversationId = event.conversation_id;

  if (conversationId === null) {
    return;
  }

  client.setQueryData<ProgressNote | null>(gitProgressKey(envKey, conversationId), (old) => {
    if (old && old.seq >= event.seq) {
      return old;
    }

    return { progress: event.data, seq: event.seq, atMs: Date.parse(event.at) };
  });
}
