import { shellPart } from "../../shell/shell-bridge.ts";

export type DesktopPrefs = {
  global_shortcut: string | null;
  confirm_quit: boolean;
  quit_twice: boolean;
  spellcheck: boolean;
};

export type DesktopPrefsPart = {
  read(): Promise<DesktopPrefs>;
  write(prefs: DesktopPrefs): Promise<DesktopPrefs>;
};

/* null outside the desktop app */
export function desktopPrefsPart(): DesktopPrefsPart | null {
  return shellPart<DesktopPrefsPart>("desktopPrefs", ["read", "write"]);
}

export function withPatch(prefs: DesktopPrefs, patch: Partial<DesktopPrefs>): DesktopPrefs {
  return { ...prefs, ...patch };
}

export function problemText(error: unknown): string {
  return typeof error === "string" && error !== "" ? error : "The desktop app refused that change.";
}
