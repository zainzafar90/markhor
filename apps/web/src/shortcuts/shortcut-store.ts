import { actionById, defaultBindings, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo, type Combo } from "./shortcut-combo.ts";

export const SHORTCUTS_KEY = "zenro.shortcuts";

const UNREADABLE = "Saved shortcuts could not be read";

const NOT_SAVED = "This browser would not save the shortcut";

export type ShortcutStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/* id * means whole file unusable */
export type Problem = { id: string; reason: string };

export type Loaded = { bindings: Bindings; problems: Problem[] };

export type SaveResult = { ok: true; warning?: string } | { ok: false; reason: string };

/* only changed actions; null is unassigned */
type Saved = Record<string, string | null>;

function isSaved(value: unknown): value is Saved {
  return (
    typeof value === "object" &&
    value !== null &&
    !Array.isArray(value) &&
    Object.values(value).every((each) => each === null || typeof each === "string")
  );
}

type Read = { kind: "saved"; saved: Saved } | { kind: "bad"; reason: string };

function readSaved(storage: ShortcutStorage | null): Read {
  try {
    const raw = storage?.getItem(SHORTCUTS_KEY) ?? null;

    if (raw === null) {
      return { kind: "saved", saved: {} };
    }

    const parsed: unknown = JSON.parse(raw);

    return isSaved(parsed) ? { kind: "saved", saved: parsed } : { kind: "bad", reason: UNREADABLE };
  } catch (error) {
    console.warn("zenro: shortcuts unreadable", error);
    return { kind: "bad", reason: UNREADABLE };
  }
}

type Candidate = { id: ActionId; combo: Combo | null };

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

function firstRefusal(
  kept: ReadonlyMap<ActionId, Combo | null>,
  bindings: Bindings,
  env: CollisionEnv,
): { id: ActionId; reason: string } | null {
  for (const [id, combo] of kept) {
    const verdict = combo && checkCollision(combo, id, bindings, env);

    if (verdict?.kind === "refused") {
      return { id, reason: verdict.reason };
    }
  }

  return null;
}

/* bad keys revert to default; repeat until stable */
function settle(candidates: Candidate[], env: CollisionEnv, problems: Problem[]): Bindings {
  const defaults = defaultBindings(env.platform);
  const kept = new Map(candidates.map((each) => [each.id, each.combo]));

  for (let round = 0; round <= candidates.length; round += 1) {
    const bindings = new Map([...defaults, ...kept]);
    const bad = firstRefusal(kept, bindings, env);

    if (!bad) {
      return bindings;
    }

    problems.push(bad);
    kept.delete(bad.id);
  }

  return new Map([...defaults, ...kept]);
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

  return { bindings: settle(candidates, env, problems), problems };
}

function write(storage: ShortcutStorage, saved: Saved, failure: string): SaveResult {
  try {
    if (Object.keys(saved).length === 0) {
      storage.removeItem(SHORTCUTS_KEY);
    } else {
      storage.setItem(SHORTCUTS_KEY, JSON.stringify(saved));
    }
  } catch (error) {
    console.warn(failure, error);
    return { ok: false, reason: NOT_SAVED };
  }

  return { ok: true };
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

  return write(storage, saved, "zenro: shortcut not reset");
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
    return { ok: false, reason: verdict.reason };
  }

  const read = readSaved(storage);
  const saved = read.kind === "saved" ? read.saved : {};

  saved[id] = parsed ? serializeCombo(parsed.combo, env.platform) : null;

  const written = write(storage, saved, "zenro: shortcut not saved");

  if (!written.ok) {
    return written;
  }

  return verdict.kind === "warn" ? { ok: true, warning: verdict.reason } : { ok: true };
}
