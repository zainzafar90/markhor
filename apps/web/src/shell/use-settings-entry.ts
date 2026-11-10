import { useCallback } from "react";

import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import type { ChatWorkspace } from "./chat-workspace.ts";
import { useViewHotkeys } from "./view-hotkeys/shell-view-hotkeys.ts";
import { settingsView, type MainView } from "./use-main-view.ts";

/* opens on the open chat's project */
export function settingsEntryView(envKey: string | null, projectId: string | null): MainView {
  return settingsView(null, { envKey, projectId });
}

export function useSettingsEntry(
  view: MainView,
  showView: (view: MainView) => void,
  closeDrawer: () => void,
  workspace: ChatWorkspace | null,
): { open: boolean; toggle(): void; leave(): void } {
  const open = view.kind === "settings";
  const envKey = workspace?.envKey ?? null;
  const projectId = workspace?.summary?.project_id ?? null;
  const openSettings = useCallback(() => {
    closeDrawer();
    showView(settingsEntryView(envKey, projectId));
  }, [envKey, projectId, closeDrawer, showView]);
  const leave = useCallback(() => {
    closeDrawer();
    showView({ kind: "chat" });
  }, [closeDrawer, showView]);

  useActionHotkey("settings.open", openSettings);
  useViewHotkeys(showView, closeDrawer, workspace);

  return { open, toggle: open ? leave : openSettings, leave };
}
