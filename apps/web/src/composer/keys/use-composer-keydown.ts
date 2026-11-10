import type { KeyboardEvent } from "react";

import { sendKeySetting } from "../../feel/feel-send-key.ts";
import { useShortcutBindings } from "../../shortcuts/use-shortcut-bindings.ts";
import { composerKeyDown, type KeyDeps } from "../composer-keydown.ts";

export function useComposerKeyDown(
  deps: Omit<KeyDeps, "bindings" | "sendKey">,
): (event: KeyboardEvent<HTMLTextAreaElement>) => void {
  const { bindings } = useShortcutBindings();

  return composerKeyDown({ ...deps, bindings, sendKey: sendKeySetting.use() });
}
