import {
  defaultBindings,
  isSecond,
  pairable,
  secondSlot,
  slotAction,
  toSlot,
  type Bindings,
  type SlotId,
} from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import { parseCombo, serializeCombo } from "./shortcut-combo.ts";
import { settleBindings, type Candidate } from "./shortcut-settle.ts";
import { carryUnassigned, newDefaults } from "./shortcut-new-defaults.ts";
import {
  readSaved,
  UNREADABLE,
  writeSaved,
  type Saved,
  type ShortcutStorage,
} from "./shortcut-storage.ts";

const UNREADABLE_VALUE = "Saved value could not be read";

/* id * means whole file unusable */
export type Problem = { id: string; reason: string };

export type Loaded = { bindings: Bindings; problems: Problem[] };

/* by names the action holding the key */
export type SaveResult =
  | { ok: true; warning?: string }
  | { ok: false; reason: string; by?: SlotId };

function parseSaved(saved: Saved, env: CollisionEnv, problems: Problem[]): Candidate[] {
  const out: Candidate[] = [];

  for (const [id, text] of Object.entries(saved)) {
    const slot = toSlot(id);

    if (slot === null) {
      problems.push({ id, reason: "Not a Markhor shortcut" });
      continue;
    }

    if (text === null) {
      out.push({ id: slot, combo: null });
      continue;
    }

    const parsed = parseCombo(text, env.platform);

    if (parsed.ok) {
      out.push({ id: slot, combo: parsed.combo });
    } else {
      problems.push({ id, reason: parsed.reason });
    }
  }

  return out;
}

function settleSaved(saved: Saved, env: CollisionEnv, knownActions?: string[]): Loaded {
  const problems: Problem[] = [];
  const candidates = parseSaved(saved, env, problems);

  const incoming = newDefaults(saved, candidates, env, knownActions);
  const { bindings, refused } = settleBindings(incoming.candidates, env);

  return { bindings, problems: [...problems, ...incoming.problems, ...refused] };
}

export function loadBindings(storage: ShortcutStorage | null, env: CollisionEnv): Loaded {
  const read = readSaved(storage);

  if (read.kind === "bad") {
    return {
      bindings: defaultBindings(env.platform),
      problems: [{ id: "*", reason: read.reason }],
    };
  }

  const loaded = settleSaved(read.saved, env, read.knownActions);
  const unread = read.invalid.map((id) => ({ id, reason: UNREADABLE_VALUE }));

  return { ...loaded, problems: [...unread, ...loaded.problems] };
}

/* first action a write would reset to default */
export function brokenBy(before: Saved, after: Saved, env: CollisionEnv): Problem | null {
  const was = settleSaved(before, env).problems;

  return (
    settleSaved(after, env).problems.find((now) => !was.some((old) => old.id === now.id)) ?? null
  );
}

export function resetBinding(
  storage: ShortcutStorage | null,
  slot: SlotId,
  env: CollisionEnv,
): SaveResult {
  const read = readSaved(storage);
  const id = slotAction(slot)?.id;

  if (storage === null || read.kind === "bad" || id === undefined) {
    return { ok: false, reason: UNREADABLE };
  }

  const before = carryUnassigned(read.saved, loadBindings(storage, env).bindings);

  if (!(id in before) && !(secondSlot(id) in before)) {
    return { ok: true };
  }

  const saved = { ...before };

  delete saved[id];
  delete saved[secondSlot(id)];

  const broken = brokenBy(before, saved, env);

  if (broken !== null) {
    return { ok: false, reason: `The default key is taken: ${broken.reason}` };
  }

  return writeSaved(storage, saved);
}

/* only the bindings; every other setting stays */
export function resetAllBindings(storage: ShortcutStorage | null): SaveResult {
  if (storage === null) {
    return { ok: false, reason: "Shortcuts cannot be saved here" };
  }

  return writeSaved(storage, {});
}

/* text null clears to unassigned */
export function saveBinding(
  storage: ShortcutStorage | null,
  id: SlotId,
  text: string | null,
  env: CollisionEnv,
): SaveResult {
  const action = slotAction(id);
  const parsed = text === null ? null : parseCombo(text, env.platform);

  if (action && isSecond(id) && !pairable(action.id)) {
    return { ok: false, reason: "This shortcut takes one key" };
  }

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
  const saved = carryUnassigned(read.kind === "saved" ? read.saved : {}, current);

  saved[id] = parsed ? serializeCombo(parsed.combo, env.platform) : null;

  const written = writeSaved(storage, saved);

  if (!written.ok) {
    return written;
  }

  return verdict.kind === "warn" ? { ok: true, warning: verdict.reason } : { ok: true };
}
