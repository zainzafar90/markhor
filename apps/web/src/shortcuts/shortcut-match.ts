import { secondSlot, slotAction, type ActionId, type Bindings } from "./shortcut-actions.ts";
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

/* first slot, then the second */
export function combosOf(id: ActionId, bindings: Bindings): Combo[] {
  return [bindings.get(id), bindings.get(secondSlot(id))].filter(
    (combo): combo is Combo => combo !== null && combo !== undefined,
  );
}

export function matchesAction(event: MatchEvent, id: ActionId, bindings: Bindings): boolean {
  return combosOf(id, bindings).some((combo) => matchesCombo(event, combo));
}

/* event combo is read once per scan */
export function findAction(event: MatchEvent, bindings: Bindings): ActionId | null {
  const pressed = comboOf(event);

  if (pressed === null) {
    return null;
  }

  for (const [slot, combo] of bindings) {
    if (combo !== null && sameCombo(pressed, combo)) {
      return slotAction(slot)?.id ?? null;
    }
  }

  return null;
}
