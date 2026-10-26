import { defaultBindings, type ActionId, type Bindings } from "./shortcut-actions.ts";
import { parseCombo, type Platform } from "./shortcut-combo.ts";

/* text null leaves the action unassigned */
export function rebound(platform: Platform, id: ActionId, text: string | null): Bindings {
  const parsed = text === null ? null : parseCombo(text, platform);

  if (parsed && !parsed.ok) {
    throw new Error(`fixture combo ${text} does not parse: ${parsed.reason}`);
  }

  return new Map([...defaultBindings(platform), [id, parsed ? parsed.combo : null]]);
}
