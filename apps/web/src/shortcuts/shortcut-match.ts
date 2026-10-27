import type { ActionId, Bindings } from "./shortcut-actions.ts";
import { comboFromEvent, sameCombo, type Combo, type KeyEventLike } from "./shortcut-combo.ts";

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

export function matchesAction(event: MatchEvent, id: ActionId, bindings: Bindings): boolean {
  return matchesCombo(event, bindings.get(id) ?? null);
}

/* the event's combo is read once for the whole scan */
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
