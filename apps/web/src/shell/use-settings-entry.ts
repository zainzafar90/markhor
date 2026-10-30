import { useCallback } from "react";

import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { settingsView, type MainView } from "./use-main-view.ts";

/* the gear, the rail and Cmd+, all open or leave the settings view */
export function useSettingsEntry(
  view: MainView,
  showView: (view: MainView) => void,
  closeDrawer: () => void,
): { open: boolean; toggle(): void; leave(): void } {
  const open = view.kind === "settings";
  const openSettings = useCallback(() => {
    closeDrawer();
    showView(settingsView(null));
  }, [closeDrawer, showView]);
  const leave = useCallback(() => {
    closeDrawer();
    showView({ kind: "chat" });
  }, [closeDrawer, showView]);

  useActionHotkey("settings.open", openSettings);

  return { open, toggle: open ? leave : openSettings, leave };
}
