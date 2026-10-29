import { shellPart } from "../../shell/shell-bridge.ts";

type ShellFolder = { reveal(path: string): void };

function folderPart(): ShellFolder | null {
  return shellPart<ShellFolder>("folder", ["reveal"]);
}

/* only the desktop app can show a folder in the OS */
export function canOpenFolder(): boolean {
  return folderPart() !== null;
}

export function openFolder(path: string): void {
  folderPart()?.reveal(path);
}

export const OPEN_FOLDER_UNAVAILABLE = "Opening a folder works in the desktop app.";

/* the menu row has little room */
export const OPEN_FOLDER_HINT = "Desktop app only";
