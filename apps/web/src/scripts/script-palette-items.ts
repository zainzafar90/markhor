import type { ProjectScript } from "../contract/project-script-contract.ts";
import { paletteItem, type PaletteItem } from "../palette/palette-item.ts";

/* one action per project script */
export function scriptItems(scripts: readonly ProjectScript[]): PaletteItem[] {
  return scripts.map((script) =>
    paletteItem(
      `script:${script.name}`,
      `Run script: ${script.name}`,
      [script.command],
      { kind: "script", name: script.name },
      { keywords: "script run" },
    ),
  );
}
