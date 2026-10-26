import { actionById, scopesOverlap, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { sameCombo, type Combo, type Platform } from "./shortcut-combo.ts";
import { comboLabel } from "./shortcut-label.ts";
import { reservedKey } from "./shortcut-reserved.ts";

export type CollisionEnv = { platform: Platform; desktopApp: boolean };

export type Verdict =
  | { kind: "free" }
  | { kind: "warn"; reason: string }
  | { kind: "refused"; reason: string; by?: ActionId };

const FUNCTION_KEY = /^F([1-9]|1[0-9])$/;

function hasAnchor(combo: Combo): boolean {
  return combo.ctrl || combo.alt || combo.meta || FUNCTION_KEY.test(combo.key);
}

function shapeReason(platform: Platform): string {
  return platform === "mac"
    ? "Use ⌘, Control or Option with a key (F1 to F19 can stand alone)"
    : "Use Ctrl or Alt with a key (F1 to F19 can stand alone)";
}

function ownerOf(combo: Combo, id: ActionId, bindings: Bindings): ActionId | null {
  const own = actionById(id);

  if (!own) {
    return null;
  }

  for (const [other, bound] of bindings) {
    const action = actionById(other);

    if (
      other !== id &&
      bound &&
      action &&
      scopesOverlap(own.scope, action.scope) &&
      sameCombo(bound, combo)
    ) {
      return other;
    }
  }

  return null;
}

/* every shortcut picker asks this first */
export function checkCollision(
  combo: Combo,
  id: ActionId,
  bindings: Bindings,
  env: CollisionEnv,
): Verdict {
  const reserved = reservedKey(combo, env);

  if (reserved && reserved.kind !== "browser") {
    return { kind: "refused", reason: reserved.reason };
  }

  if (!hasAnchor(combo)) {
    return { kind: "refused", reason: shapeReason(env.platform) };
  }

  const owner = ownerOf(combo, id, bindings);
  const action = owner === null ? undefined : actionById(owner);

  if (owner !== null && action) {
    return {
      kind: "refused",
      reason: `${comboLabel(combo, env.platform)} is used by ${action.label}`,
      by: owner,
    };
  }

  if (reserved) {
    return { kind: "warn", reason: reserved.reason };
  }

  return { kind: "free" };
}
