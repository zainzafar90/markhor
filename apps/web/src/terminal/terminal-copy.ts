import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { TerminalEnd } from "../contract/workspace/terminal-contract.ts";

export const GONE_END: TerminalEnd = { reason: "server_stopped", exit_code: null };

export function endedLabel(end: TerminalEnd): string {
  switch (end.reason) {
    case "exited":
      return end.exit_code === null || end.exit_code === 0
        ? "Ended: the shell exited"
        : `Ended: the shell exited with code ${end.exit_code}`;
    case "closed":
      return "Ended: closed";
    case "chat_archived":
      return "Ended: the chat was archived";
    case "idle":
      return "Ended: idle too long";
    case "server_stopped":
      return "Ended: server restarted";
  }
}

export function openRefusal(code: ErrorCode, message: string): string {
  return code === "path_not_found"
    ? "This chat's folder is gone, so no terminal can open."
    : message;
}

export const OFF_COPY = {
  device_off: "Terminal is off for this device.",
  public_bind: "Terminal is refused because this server accepts public connections.",
} as const;

export const TURN_ON_HELP =
  "Turn it on from the host with `markhor device terminal <id> on`, or from a device that already has it.";
