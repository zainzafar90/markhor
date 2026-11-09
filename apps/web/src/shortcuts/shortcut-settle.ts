import { defaultBindings, isSecond, type Bindings, type SlotId } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { sameCombo, type Combo } from "./shortcut-combo.ts";

export type Candidate = { id: SlotId; combo: Combo | null };

type Refused = { id: SlotId; reason: string };

function firstRefusal(
  kept: ReadonlyMap<SlotId, Combo | null>,
  bindings: Bindings,
  env: CollisionEnv,
): Refused | null {
  for (const [id, combo] of kept) {
    const verdict = combo && checkCollision(combo, id, bindings, env);

    if (verdict?.kind === "refused") {
      return { id, reason: verdict.reason };
    }
  }

  return null;
}

/* a saved key outranks an unsaved second default */
export function yielding(defaults: Bindings, kept: ReadonlyMap<SlotId, Combo | null>): Bindings {
  const saved = [...kept.values()];

  return new Map(
    [...defaults].filter(
      ([slot, combo]) =>
        kept.has(slot) ||
        !isSecond(slot) ||
        !saved.some((each) => each !== null && combo !== null && sameCombo(each, combo)),
    ),
  );
}

/* bad keys revert to default; repeat until stable */
export function settleBindings(
  candidates: Candidate[],
  env: CollisionEnv,
): { bindings: Bindings; refused: Refused[] } {
  const kept = new Map(candidates.map((each) => [each.id, each.combo]));
  const defaults = yielding(defaultBindings(env.platform), kept);
  const refused: Refused[] = [];

  for (let round = 0; round <= candidates.length; round += 1) {
    const bindings = new Map([...defaults, ...kept]);
    const bad = firstRefusal(kept, bindings, env);

    if (!bad) {
      return { bindings, refused };
    }

    refused.push(bad);
    kept.delete(bad.id);
  }

  return { bindings: new Map([...defaults, ...kept]), refused };
}
