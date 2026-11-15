import { inMobileApp } from "../shell/mobile-shell.ts";

export const MOBILE_SHELL_NOTE = "Open on another device to play";

/* Tauri phone shells cannot refuse the file picker */
export function canPlayPagesHere(): boolean {
  return !inMobileApp();
}
