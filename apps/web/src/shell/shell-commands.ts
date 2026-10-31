import { useEffect } from "react";

import { useLatest } from "../ui/use-latest.ts";

export type ShellCommand = "back" | "forward" | "toggle-sidebar" | "new-chat";

const COMMANDS: readonly ShellCommand[] = ["back", "forward", "toggle-sidebar", "new-chat"];

const EVENT = "markhor:command";

export function parseShellCommand(value: unknown): ShellCommand | null {
  return COMMANDS.find((name) => name === value) ?? null;
}

export function sendShellCommand(command: ShellCommand): void {
  window.dispatchEvent(new CustomEvent(EVENT, { detail: command }));
}

/* the desktop menu bar and the header buttons speak this */
export function useShellCommands(handlers: Record<ShellCommand, () => void>): void {
  const latest = useLatest(handlers);

  useEffect(() => {
    const listener = (event: Event): void => {
      const command = parseShellCommand(event instanceof CustomEvent ? event.detail : null);

      if (command !== null) {
        latest.current[command]();
      }
    };

    window.addEventListener(EVENT, listener);

    return () => window.removeEventListener(EVENT, listener);
  }, [latest]);
}
