import type { Action, ActionId, Digit } from "../shortcut-actions.ts";

const DIGITS: readonly Digit[] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

function chat(id: ActionId, label: string, fallback: string): Action {
  return { id, label, group: "Chats", scope: "global", hold: false, fallback };
}

export const CHAT_ACTIONS: readonly Action[] = [
  chat("chat.new", "New chat", "Mod+N"),
  chat("chat.recent.next", "Next recent chat", "Ctrl+Tab"),
  chat("chat.recent.previous", "Previous recent chat", "Ctrl+Shift+Tab"),
  chat("chat.above", "Chat above", "Mod+ArrowUp"),
  chat("chat.below", "Chat below", "Mod+ArrowDown"),
  chat("chat.next-up", "Next up", "Mod+J"),
  chat("chat.pin", "Pin or unpin chat", "Mod+Alt+Y"),
  chat("chat.archive", "Archive chat", "Mod+Alt+Z"),
  ...DIGITS.map((digit) => chat(`chat.jump.${digit}`, `Chat ${digit}`, `Mod+${digit}`)),
];
