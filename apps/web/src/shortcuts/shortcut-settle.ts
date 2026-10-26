import { defaultBindings, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import type { Combo } from "./shortcut-combo.ts";

export type Candidate = { id: ActionId; combo: Combo | null };

type Refused = { id: ActionId; reason: string };

function firstRefusal(
  kept: ReadonlyMap<ActionId, Combo | null>,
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

/* bad keys revert to default; repeat until stable */
export function settleBindings(
  candidates: Candidate[],
  env: CollisionEnv,
): { bindings: Bindings; refused: Refused[] } {
  const defaults = defaultBindings(env.platform);
  const kept = new Map(candidates.map((each) => [each.id, each.combo]));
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
