import { atMost, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { max } from "./bench-stats.ts";
import type { FanOutResult } from "./scenario-fan-out.ts";

const LISTED_MS = 100;
const QUEUED_MS = 150;
const WORKTREE_MS = 2_000;
const TARGETS = 4;
const SEND_OVERHEAD = 1.01;

export function fanOutGates(result: FanOutResult): Gate[] {
  const ratio = result.sentBytes / result.imageBytes;

  return [
    onceWithin(
      "S43",
      "Send to 4 chats and group row readable, server",
      result.listedMs,
      LISTED_MS,
      "sends",
    ),
    once(
      "S43",
      "Chats listed per send",
      `${TARGETS}`,
      `${result.chatsAdded}`,
      result.chatsAdded,
      result.chatsAdded === TARGETS,
    ),
    onceWithin("S43", "4 first prompts queued, no worktree", result.queuedMs, QUEUED_MS, "sends"),
    onceWithin(
      "S43",
      "4 worktrees in parallel, 10k-file repo",
      result.worktreeMs,
      WORKTREE_MS,
      "sends",
    ),
    once(
      "S43",
      "Upload bytes, 1 image to 4 targets",
      `1× the image (≤ ${SEND_OVERHEAD}×)`,
      `${ratio.toFixed(3)}× sent, ${result.storedBytes} stored`,
      ratio,
      atMost(ratio, SEND_OVERHEAD) && result.storedBytes === result.imageBytes,
    ),
  ];
}

export function fanOutNotes(result: FanOutResult): Note[] {
  return [
    { scenario: "S43", name: "Slowest 4-worktree send", value: ms(max(result.worktreeMs)) },
    {
      scenario: "S43",
      name: "Sidebar paint (300 ms) and compare paint (200 ms)",
      value: "not measured: this group runs no browser",
    },
  ];
}
