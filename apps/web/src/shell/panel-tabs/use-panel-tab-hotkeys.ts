import { useActionHotkey } from "../../shortcuts/use-action-hotkey.ts";
import type { PanelTab } from "../panel-memory.ts";

/* a null toggle leaves the keys alone */
export function usePanelTabHotkeys(toggle: ((tab: PanelTab) => void) | null): void {
  useActionHotkey("panel.terminal", toggle && (() => toggle("terminal")));
  useActionHotkey("panel.diff", toggle && (() => toggle("diff")));
  useActionHotkey("panel.preview", toggle && (() => toggle("preview")));
  useActionHotkey("panel.files", toggle && (() => toggle("files")));
}
