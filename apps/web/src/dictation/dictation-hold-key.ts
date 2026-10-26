import {
  comboFromEvent,
  sameCombo,
  type Combo,
  type KeyEventLike,
} from "../shortcuts/shortcut-combo.ts";

export type HoldKeyEvent = KeyEventLike & Pick<KeyboardEvent, "repeat">;

export type HoldKeyAction = "press" | "repeat" | "release" | "none";

const MODIFIER_OF: Record<string, keyof Combo> = {
  Meta: "meta",
  Control: "ctrl",
  Alt: "alt",
  Shift: "shift",
};

function releasesCombo(event: HoldKeyEvent, combo: Combo): boolean {
  const modifier = MODIFIER_OF[event.key];

  if (modifier !== undefined) {
    return combo[modifier] === true;
  }

  return comboFromEvent(event)?.key === combo.key;
}

/* keyup of any held part ends the hold */
export function holdKeyAction(
  type: "keydown" | "keyup",
  event: HoldKeyEvent,
  combo: Combo,
): HoldKeyAction {
  if (type === "keyup") {
    return releasesCombo(event, combo) ? "release" : "none";
  }

  const pressed = comboFromEvent(event);

  if (pressed === null || !sameCombo(pressed, combo)) {
    return "none";
  }

  return event.repeat ? "repeat" : "press";
}
