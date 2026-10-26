import { atMost, ms, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { RewindResult } from "./scenario-rewind.ts";

const CHAT_MS = 300;
const FILES_MS = 1_000;
const UNDO_MS = 1_000;
const FORK_MS = 1_000;
/* the chat-only budget plus one send accepted */
const RETRY_MS = 400;

function gate(name: string, samples: readonly number[], limit: number): Gate {
  const p95 = percentile(samples, 0.95);

  return {
    scenario: "S20",
    name,
    target: `p95 ≤ ${limit} ms`,
    measured: `${ms(p95)} (${samples.length} samples)`,
    value: p95,
    kind: "server-once",
    pass: atMost(p95, limit),
  };
}

export function rewindGates(result: RewindResult): Gate[] {
  const worstUndo = [...result.undoChatMs, ...result.undoFilesMs];

  return [
    gate(`Rewind chat only, ${result.turns}-turn chat (server)`, result.rewindChatMs, CHAT_MS),
    gate(`Rewind with ${result.changedFiles} files (server)`, result.rewindFilesMs, FILES_MS),
    gate("Undo rewind, chat and files (server)", worstUndo, UNDO_MS),
    gate(
      `Retry: rewind then resend accepted, ${result.turns}-turn chat (server)`,
      result.retryMs,
      RETRY_MS,
    ),
    gate(
      `Fork of a ${result.forkBlocks.toLocaleString("en")}-block chat (server)`,
      result.forkMs,
      FORK_MS,
    ),
  ];
}

export function rewindNotes(result: RewindResult): Note[] {
  return [
    {
      scenario: "S20",
      name: "Not measured here",
      value:
        "click to fold painted, composer filled, retry click to resend painted, and fork to chat open need a browser run",
    },
    {
      scenario: "S20",
      name: "Median, chat only",
      value: `${ms(percentile(result.rewindChatMs, 0.5))} rewind, ${ms(percentile(result.undoChatMs, 0.5))} undo`,
    },
  ];
}
