import type { FrecencyTable } from "../palette/palette-frecency.ts";
import { frecencyScore } from "../palette/palette-frecency.ts";
import { paletteItem, type PaletteItem } from "../palette/palette-item.ts";

/* palette rows shown at once */
export const FILE_LIMIT = 200;

export function fileName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

export function fileDir(path: string): string {
  const at = path.lastIndexOf("/");

  return at === -1 ? "" : path.slice(0, at);
}

/* the extension names the grammar */
export function fileLanguage(path: string): string | null {
  const name = fileName(path);
  const at = name.lastIndexOf(".");

  return at <= 0 ? null : name.slice(at + 1).toLowerCase();
}

/* name first so its matches outrank folders */
export function fileItems(
  envKey: string,
  conversationId: string,
  files: readonly string[],
): PaletteItem[] {
  return files.map((path) =>
    paletteItem(
      `file:${envKey}:${conversationId}:${path}`,
      fileName(path),
      [fileDir(path)],
      { kind: "file", envKey, conversationId, path },
      { keywords: path },
    ),
  );
}

/* no query: recently picked files lead */
export function recentFiles(
  items: readonly PaletteItem[],
  frecency: FrecencyTable,
  now: number,
): PaletteItem[] {
  const score = (item: PaletteItem): number => frecencyScore(frecency.get(item.key), now);

  return items.toSorted((one, two) => score(two) - score(one)).slice(0, FILE_LIMIT);
}
