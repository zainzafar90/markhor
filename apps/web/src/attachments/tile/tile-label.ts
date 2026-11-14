import { formatBytes } from "../attachment-limits.ts";
import { tileStateText, type Tile } from "../attachment-tile.ts";

const MAX_EXTENSION = 4;

/* "report.final.pdf" becomes "PDF"; none: "FILE" */
export function extensionLabel(name: string): string {
  const dot = name.lastIndexOf(".");
  const extension = dot < 0 ? "" : name.slice(dot + 1);

  if (extension === "" || extension.length > MAX_EXTENSION) {
    return "FILE";
  }

  return extension.toUpperCase();
}

export function tileLabel(tile: Tile): string {
  const status = tileStateText(tile.state);
  const base = `${tile.name}, ${formatBytes(tile.size)}`;

  return status === null ? base : `${base}. ${status}`;
}

export function isBadTile(tile: Tile): boolean {
  return ["refused", "failed", "lost"].includes(tile.state.kind);
}
