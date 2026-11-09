import { defaultBindings, type Bindings, type SlotId } from "./shortcut-actions.ts";
import { parseCombo, type Combo, type Platform } from "./shortcut-combo.ts";
import { yielding } from "./shortcut-settle.ts";

/* text null leaves the action unassigned */
export function rebound(platform: Platform, id: SlotId, text: string | null): Bindings {
  const parsed = text === null ? null : parseCombo(text, platform);

  if (parsed && !parsed.ok) {
    throw new Error(`fixture combo ${text} does not parse: ${parsed.reason}`);
  }

  const kept = new Map<SlotId, Combo | null>([[id, parsed ? parsed.combo : null]]);

  return new Map([...yielding(defaultBindings(platform), kept), ...kept]);
}
