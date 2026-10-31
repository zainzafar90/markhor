import type { TimelineTurns } from "../contract/conversation/timeline-contract.ts";

export type TurnChoice = { ordinal: number; label: string; grouped: boolean };

export function shareTurnChoices(turns: TimelineTurns): TurnChoice[] {
  let seen = 0;

  return turns.groups.map((group) => {
    const first = seen + 1;
    const grouped = group.turns > 1;
    const label = grouped
      ? `Turn ${first} · first of turns ${first}–${seen + group.turns}`
      : `Turn ${first}`;

    seen += group.turns;

    return { ordinal: group.ordinal, label, grouped };
  });
}
