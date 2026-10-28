import { ACTIONS, defaultBindings, type Bindings } from "./shortcut-actions.ts";
import { checkCollision, type CollisionEnv } from "./shortcut-collision.ts";
import type { Candidate } from "./shortcut-settle.ts";
import type { Saved } from "./shortcut-storage.ts";

/* legacy actions stay fixed across upgrades */
const LEGACY_ACTIONS: readonly string[] = [
  "chat.new",
  "chat.recent.next",
  "chat.recent.previous",
  "chat.above",
  "chat.below",
  "chat.next-up",
  "chat.jump.1",
  "chat.jump.2",
  "chat.jump.3",
  "chat.jump.4",
  "chat.jump.5",
  "chat.jump.6",
  "chat.jump.7",
  "chat.jump.8",
  "chat.jump.9",
  "palette.open",
  "find.chat",
  "search.project",
  "composer.flip",
  "composer.stash",
  "editor.save",
  "dictation.hold",
  "voice.mode",
  "panel.details",
  "usage.island",
];

export function newDefaults(
  saved: Saved,
  candidates: readonly Candidate[],
  env: CollisionEnv,
  knownActions: readonly string[] = LEGACY_ACTIONS,
): { candidates: Candidate[]; problems: { id: string; reason: string }[] } {
  const bindings = new Map([
    ...defaultBindings(env.platform),
    ...candidates.map((each) => [each.id, each.combo] as const),
  ]);
  const additions: Candidate[] = [];
  const problems: { id: string; reason: string }[] = [];

  for (const action of ACTIONS) {
    const combo = bindings.get(action.id);

    if (knownActions.includes(action.id) || action.id in saved || !combo) {
      continue;
    }

    const collision = checkCollision(combo, action.id, bindings, env);

    if (collision.kind === "refused" && collision.by !== undefined && collision.by in saved) {
      additions.push({ id: action.id, combo: null });
      problems.push({
        id: action.id,
        reason: "New shortcut is unassigned; its default key is taken",
      });
    }
  }

  return { candidates: [...candidates, ...additions], problems };
}

export function carryUnassigned(saved: Saved, bindings: Bindings): Saved {
  const carried = { ...saved };

  for (const [id, combo] of bindings) {
    if (combo === null && !(id in carried)) {
      carried[id] = null;
    }
  }

  return carried;
}
