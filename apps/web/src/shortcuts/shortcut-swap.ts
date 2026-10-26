import { actionById, type ActionId } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo } from "./shortcut-combo.ts";
import { readSaved, writeSaved, type ShortcutStorage } from "./shortcut-storage.ts";
import { loadBindings, type SaveResult } from "./shortcut-store.ts";

/* the owner of text moves to this action's previous key, in one write */
export function swapBinding(
  storage: ShortcutStorage | null,
  id: ActionId,
  text: string,
  env: CollisionEnv,
): SaveResult {
  const parsed = parseCombo(text, env.platform);

  if (!parsed.ok || storage === null || !actionById(id)) {
    return {
      ok: false,
      reason: parsed.ok ? "Shortcuts cannot be saved here" : parsed.reason,
    };
  }

  const current = loadBindings(storage, env).bindings;
  const verdict = checkCollision(parsed.combo, id, current, env);

  if (verdict.kind !== "refused") {
    return { ok: false, reason: "No other action uses this key" };
  }

  if (verdict.by === undefined) {
    return { ok: false, reason: verdict.reason };
  }

  const previous = current.get(id) ?? null;
  const after = new Map([...current, [id, parsed.combo], [verdict.by, previous]]);
  const homeless = previous && checkCollision(previous, verdict.by, after, env);

  if (homeless && homeless.kind === "refused") {
    return { ok: false, reason: homeless.reason };
  }

  const read = readSaved(storage);
  const saved = read.kind === "saved" ? read.saved : {};

  saved[id] = serializeCombo(parsed.combo, env.platform);
  saved[verdict.by] = previous && serializeCombo(previous, env.platform);

  return writeSaved(storage, saved, "zenro: shortcuts not swapped");
}
