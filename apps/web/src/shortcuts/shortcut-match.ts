import { actionById, defaultCombo, type ActionId, type Bindings } from "./shortcut-actions.ts";
import {
  comboFromEvent,
  parseCombo,
  sameCombo,
  type Combo,
  type KeyEventLike,
} from "./shortcut-combo.ts";

/* code is missing on synthetic events */
export type MatchEvent = Omit<KeyEventLike, "code"> & {
  code?: string;
  isComposing?: boolean;
  keyCode?: number;
  getModifierState?(key: string): boolean;
};

/* IME 229 and AltGr type text */
function typesText(event: MatchEvent): boolean {
  return (
    event.isComposing === true ||
    event.keyCode === 229 ||
    event.key === "Process" ||
    event.getModifierState?.("AltGraph") === true
  );
}

function comboOf(event: MatchEvent): Combo | null {
  if (typesText(event)) {
    return null;
  }

  return comboFromEvent({
    key: event.key,
    code: event.code ?? "",
    ctrlKey: event.ctrlKey,
    metaKey: event.metaKey,
    altKey: event.altKey,
    shiftKey: event.shiftKey,
  });
}

export function matchesCombo(event: MatchEvent, combo: Combo | null): boolean {
  if (combo === null) {
    return false;
  }

  const pressed = comboOf(event);

  return pressed !== null && sameCombo(pressed, combo);
}

function alsoCombo(id: ActionId, bindings: Bindings): Combo | null {
  const action = actionById(id);
  const own = bindings.get(id) ?? null;

  if (action?.also === undefined || own === null) {
    return null;
  }

  const kept = (["mac", "other"] as const).some((platform) => {
    const fallback = defaultCombo(action, platform);

    return fallback !== null && sameCombo(own, fallback);
  });
  const parsed = parseCombo(action.also, "other");

  if (!kept || !parsed.ok) {
    return null;
  }

  const taken = [...bindings].some(
    ([other, combo]) => other !== id && combo !== null && sameCombo(combo, parsed.combo),
  );

  return taken ? null : parsed.combo;
}

/* the second combo only while the first is default */
export function combosOf(id: ActionId, bindings: Bindings): Combo[] {
  const own = bindings.get(id) ?? null;
  const also = alsoCombo(id, bindings);

  return [own, also].filter((combo): combo is Combo => combo !== null);
}

export function matchesAction(event: MatchEvent, id: ActionId, bindings: Bindings): boolean {
  return combosOf(id, bindings).some((combo) => matchesCombo(event, combo));
}

/* event combo is read once per scan */
export function findAction<Id extends string>(
  event: MatchEvent,
  bindings: ReadonlyMap<Id, Combo | null>,
): Id | null {
  const pressed = comboOf(event);

  if (pressed === null) {
    return null;
  }

  for (const [id, combo] of bindings) {
    if (combo !== null && sameCombo(pressed, combo)) {
      return id;
    }
  }

  return null;
}
