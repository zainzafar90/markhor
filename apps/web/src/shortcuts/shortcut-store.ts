import { actionById, defaultBindings, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo } from "./shortcut-combo.ts";
import { settleBindings, type Candidate } from "./shortcut-settle.ts";
import {
  readSaved,
  UNREADABLE,
  writeSaved,
  type Saved,
  type ShortcutStorage,
} from "./shortcut-storage.ts";

/* id * means whole file unusable */
export type Problem = { id: string; reason: string };

export type Loaded = { bindings: Bindings; problems: Problem[] };

/* by names the action that holds a refused key */
export type SaveResult =
  | { ok: true; warning?: string }
  | { ok: false; reason: string; by?: ActionId };

function parseSaved(saved: Saved, env: CollisionEnv, problems: Problem[]): Candidate[] {
  const out: Candidate[] = [];

  for (const [id, text] of Object.entries(saved)) {
    const action = actionById(id);

    if (!action) {
      problems.push({ id, reason: "Not a Zenro shortcut" });
      continue;
    }

    if (text === null) {
      out.push({ id: action.id, combo: null });
      continue;
    }

    const parsed = parseCombo(text, env.platform);

    if (parsed.ok) {
      out.push({ id: action.id, combo: parsed.combo });
    } else {
      problems.push({ id, reason: parsed.reason });
    }
  }

  return out;
}

export function loadBindings(storage: ShortcutStorage | null, env: CollisionEnv): Loaded {
  const read = readSaved(storage);

  if (read.kind === "bad") {
    return {
      bindings: defaultBindings(env.platform),
      problems: [{ id: "*", reason: read.reason }],
    };
  }

  const problems: Problem[] = [];
  const candidates = parseSaved(read.saved, env, problems);

  const { bindings, refused } = settleBindings(candidates, env);

  return { bindings, problems: [...problems, ...refused] };
}

/* puts one action back to its default, leaving the rest */
export function resetBinding(storage: ShortcutStorage | null, id: ActionId): SaveResult {
  const read = readSaved(storage);

  if (storage === null || read.kind === "bad") {
    return { ok: false, reason: UNREADABLE };
  }

  if (!(id in read.saved)) {
    return { ok: true };
  }

  const saved = { ...read.saved };

  delete saved[id];

  return writeSaved(storage, saved, "zenro: shortcut not reset");
}

/* only the bindings; every other setting stays */
export function resetAllBindings(storage: ShortcutStorage | null): SaveResult {
  if (storage === null) {
    return { ok: false, reason: "Shortcuts cannot be saved here" };
  }

  return writeSaved(storage, {}, "zenro: shortcuts not reset");
}

/* text null clears to unassigned */
export function saveBinding(
  storage: ShortcutStorage | null,
  id: ActionId,
  text: string | null,
  env: CollisionEnv,
): SaveResult {
  const action = actionById(id);
  const parsed = text === null ? null : parseCombo(text, env.platform);

  if (!action || storage === null || (parsed && !parsed.ok)) {
    return {
      ok: false,
      reason: parsed && !parsed.ok ? parsed.reason : "Shortcuts cannot be saved here",
    };
  }

  const current = loadBindings(storage, env).bindings;
  const verdict = parsed
    ? checkCollision(parsed.combo, id, current, env)
    : { kind: "free" as const };

  if (verdict.kind === "refused") {
    return verdict.by === undefined
      ? { ok: false, reason: verdict.reason }
      : { ok: false, reason: verdict.reason, by: verdict.by };
  }

  const read = readSaved(storage);
  const saved = read.kind === "saved" ? read.saved : {};

  saved[id] = parsed ? serializeCombo(parsed.combo, env.platform) : null;

  const written = writeSaved(storage, saved, "zenro: shortcut not saved");

  if (!written.ok) {
    return written;
  }

  return verdict.kind === "warn" ? { ok: true, warning: verdict.reason } : { ok: true };
}
