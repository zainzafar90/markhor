import type { PaletteMenu } from "./palette-item.ts";

export const PLACEHOLDER = {
  root: "Search chats, projects and actions, or > for actions",
  "new-chat-in": "New chat in which project?",
  theme: "Pick a theme",
  files: "Go to a file in this chat's folder",
  bookmarks: "Jump to a bookmarked message",
} as const satisfies Record<PaletteMenu, string>;

const PHONE_ROOT = "Search or > for actions";

/* the full line is cut off in a phone's narrow field */
export function placeholderFor(menu: PaletteMenu, phone: boolean): string {
  return phone && menu === "root" ? PHONE_ROOT : PLACEHOLDER[menu];
}
