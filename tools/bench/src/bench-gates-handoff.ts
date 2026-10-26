import { ms, once, onceWithin, type Gate } from "./bench-gate-builders.ts";
import type { Note } from "./bench-notes.ts";
import { percentile } from "./bench-stats.ts";
import type { HandoffResult } from "./scenario-handoff.ts";

const BUILD_MS = 150;
const CHIP_MS = 200;
/* the extra time before the first prompt may cost the brief build, no more */
const EXTRA_MS = BUILD_MS;
const BYTES_PER_TOKEN = 4;

export function handoffGates(result: HandoffResult): Gate[] {
  const turns = result.turns.toLocaleString("en");
  const budgetBytes = result.budgetTokens * BYTES_PER_TOKEN;

  return [
    onceWithin(
      "S50",
      `Brief of a ${turns}-turn chat (server)`,
      result.buildMs,
      BUILD_MS,
      "samples",
    ),
    onceWithin(
      "S50",
      "Pick an agent to the chip with the brief size (server)",
      result.chipMs,
      CHIP_MS,
      "samples",
    ),
    once(
      "S50",
      "Extra time before the first prompt, against a plain send",
      `≤ ${EXTRA_MS} ms`,
      ms(result.extraMs),
      result.extraMs,
      Number.isFinite(result.extraMs) && result.extraMs <= EXTRA_MS,
    ),
    once(
      "S50",
      "Brief size against the budget",
      `≤ ${result.budgetTokens.toLocaleString("en")} tokens`,
      `${result.briefTokens.toLocaleString("en")} tokens, ${result.briefBytes.toLocaleString("en")} bytes`,
      result.briefBytes,
      result.briefBytes > 0 && result.briefBytes <= budgetBytes,
    ),
    once(
      "S50",
      "The agent is sent exactly the text the chip showed",
      "equal",
      result.promptMatchesChip ? "equal" : "different",
      Number(result.promptMatchesChip),
      result.promptMatchesChip,
    ),
  ];
}

export function handoffNotes(result: HandoffResult): Note[] {
  return [
    {
      scenario: "S50",
      name: "Median, build and pick to chip",
      value: `${ms(percentile(result.buildMs, 0.5))} build, ${ms(percentile(result.chipMs, 0.5))} pick to chip`,
    },
    {
      scenario: "S50",
      name: "Not measured here",
      value:
        "switch back sends only missed turns: covered by server tests that read the fake agent's request, since one fake agent serves this run",
    },
  ];
}
