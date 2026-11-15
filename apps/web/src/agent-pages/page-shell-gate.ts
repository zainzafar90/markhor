import { inMobileApp } from "../shell/mobile-shell.ts";

export const MOBILE_SHELL_NOTE = "Open on another device to play";
export const SAFARI_NOTE = "Safari can leak what you type into this page";
export const BROWSER_NOTE = "This browser can leak what you type into this page";

/* Tauri phone shells cannot refuse the file picker */
export function canPlayPagesHere(): boolean {
  return !inMobileApp();
}

/* only Chromium and the Mac app close every channel */
export function pageLeakNote(userAgent: string, desktopApp: boolean): string | null {
  const chromium = /Chrome\/|Chromium\//.test(userAgent);

  if (desktopApp || chromium) {
    return null;
  }

  const safari = /AppleWebKit\/.*Safari\//.test(userAgent) && !/CriOS|FxiOS|EdgiOS/.test(userAgent);

  return safari ? SAFARI_NOTE : BROWSER_NOTE;
}
