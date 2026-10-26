import type { ActionId } from "./shortcut-actions.ts";
import { hintOf, type Hint } from "./shortcut-hint.ts";
import { currentShortcutEnv, useShortcutBindings } from "./use-shortcut-bindings.ts";

export function useShortcutHint(id: ActionId): Hint | null {
  const { bindings } = useShortcutBindings();

  return hintOf(bindings, id, currentShortcutEnv().platform);
}
