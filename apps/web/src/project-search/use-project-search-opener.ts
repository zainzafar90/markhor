import type { ShellDialog } from "../shell/app-dialogs.tsx";
import { useProjectSearchHotkey } from "./use-project-search-hotkey.ts";

/* null when no chat is open; the shortcut works only then */
export function useProjectSearchOpener(
  conversationId: string | null,
  envKey: string | null,
  show: (dialog: ShellDialog) => void,
): (() => void) | null {
  const open =
    conversationId !== null && envKey !== null
      ? () => show({ kind: "project-search", envKey, conversationId })
      : null;

  useProjectSearchHotkey(open);

  return open;
}
