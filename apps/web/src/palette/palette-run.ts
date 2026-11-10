import { chatKey } from "./palette-sources.ts";
import type { PaletteCommands, PaletteItem, PaletteTarget } from "./palette-item.ts";

/* the frecency key a pick counts toward */
export function frecencyKey(itemKey: string, target: PaletteTarget): string {
  return target.kind === "hit" ? chatKey(target.envKey, target.hit.conversation_id) : itemKey;
}

/* submenus and themes stay with the palette */
export function runTarget(
  target: Exclude<PaletteTarget, { kind: "submenu" } | { kind: "theme" }>,
  commands: PaletteCommands,
  query: string,
): void {
  switch (target.kind) {
    case "action": {
      commands.run(target.action);
      return;
    }
    case "chat": {
      commands.openChat(target.envKey, target.conversationId);
      return;
    }
    case "project": {
      commands.newChatIn(target.envKey, target.projectId, target.worktree === true);
      return;
    }
    case "setting": {
      commands.openSetting(target.section, target.anchor);
      return;
    }
    case "hit": {
      commands.openHit(target.envKey, target.hit, query);
      return;
    }
    case "file": {
      commands.openFile(target.envKey, target.conversationId, target.path);
      return;
    }
    case "script": {
      commands.runScript(target.envKey, target.conversationId, target.name);
    }
  }
}

/* Shift+Enter opens a chat result beside */
export function sideChatTarget(
  item: PaletteItem | undefined,
): Extract<PaletteTarget, { kind: "chat" }> | null {
  return item && !item.disabled && item.target.kind === "chat" ? item.target : null;
}
