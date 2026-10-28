import { actionById, type ActionId } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo } from "./shortcut-combo.ts";
import { readSaved, writeSaved, type ShortcutStorage } from "./shortcut-storage.ts";
import { brokenBy, loadBindings, type SaveResult } from "./shortcut-store.ts";
import { carryUnassigned } from "./shortcut-new-defaults.ts";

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
  const before = carryUnassigned(read.kind === "saved" ? read.saved : {}, current);
  const saved = { ...before };

  saved[id] = serializeCombo(parsed.combo, env.platform);
  saved[verdict.by] = previous && serializeCombo(previous, env.platform);

  const broken = brokenBy(before, saved, env);

  if (broken !== null) {
    return { ok: false, reason: `Another action also uses this key: ${broken.reason}` };
  }

  return writeSaved(storage, saved);
}
