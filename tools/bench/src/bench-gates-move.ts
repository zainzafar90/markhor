import { KIB, atMost, mib, ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { MoveResult } from "./scenario-move.ts";

const PREVIEW_MS = 1_000;
const MOVE_MS = 10_000;
const RSS_GROWTH_MIB = 32;

export function moveGates(result: MoveResult): Gate[] {
  const turns = result.turns.toLocaleString("en");
  const growth = (result.hubRssMaxKib - result.hubRssBeforeKib) / KIB;

  return [
    onceWithin(
      "S51",
      "Dry run, hub to two peers on loopback (server)",
      result.previewMs,
      PREVIEW_MS,
      "samples",
    ),
    once(
      "S51",
      `Move a ${turns}-turn chat with 20 MiB of attachments, peer to peer through the hub`,
      `≤ ${MOVE_MS / 1_000} s`,
      ms(result.moveMs),
      result.moveMs,
      result.moved && atMost(result.moveMs, MOVE_MS),
    ),
    once(
      "S51",
      "Hub RSS growth while it relays the move",
      `≤ ${RSS_GROWTH_MIB} MiB`,
      `${growth.toFixed(1)} MiB (${mib(result.hubRssMaxKib * KIB)} at most)`,
      growth,
      atMost(growth, RSS_GROWTH_MIB),
    ),
    once(
      "S51",
      "Source after a target killed mid copy: journal head and lock",
      "head unchanged, unlocked",
      `head ${result.headBefore} to ${result.headAfter}, ${result.sourceUnlocked ? "unlocked" : "still locked"}`,
      result.headAfter - result.headBefore,
      result.headAfter === result.headBefore && result.sourceUnlocked,
    ),
  ];
}

export function moveNotes(result: MoveResult): Note[] {
  return [
    {
      scenario: "S51",
      name: "Median dry run",
      value: ms(percentile(result.previewMs, 0.5)),
    },
    {
      scenario: "S51",
      name: "Hub RSS before and at most",
      value: `${(result.hubRssBeforeKib / KIB).toFixed(1)} MiB and ${(result.hubRssMaxKib / KIB).toFixed(1)} MiB`,
    },
    {
      scenario: "S51",
      name: "Not measured here",
      value:
        "tailnet throughput and a git remote over the network: this run uses loopback and no repository",
    },
  ];
}
