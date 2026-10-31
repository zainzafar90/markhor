import type { ProjectScript } from "../contract/workspace/project-script-contract.ts";
import { paletteItem, type PaletteItem } from "../palette/palette-item.ts";

/* one action per project script */
export function scriptItems(
  scripts: readonly ProjectScript[],
  chat: { envKey: string; conversationId: string },
): PaletteItem[] {
  return scripts.map((script) =>
    paletteItem(
      `script:${chat.envKey}:${chat.conversationId}:${script.name}`,
      `Run script: ${script.name}`,
      [script.command],
      { kind: "script", ...chat, name: script.name },
      { keywords: "script run" },
    ),
  );
}
