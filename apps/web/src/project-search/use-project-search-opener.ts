import type { ShellDialog } from "../shell/app-dialogs.tsx";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";

/* shortcut works only with a chat open */
export function useProjectSearchOpener(
  conversationId: string | null,
  envKey: string | null,
  show: (dialog: ShellDialog) => void,
): (() => void) | null {
  const open =
    conversationId !== null && envKey !== null
      ? () => show({ kind: "project-search", envKey, conversationId })
      : null;

  useActionHotkey("search.project", open, { capture: true });

  return open;
}
