import { inMobileApp } from "../shell/mobile-shell.ts";
import { inDesktopApp } from "../shell/shell-bridge.ts";
import { IS_MAC } from "../shortcuts/shortcut-platform.ts";

/* the desktop app posts its own system notices */
export function hasNativeNotices(): boolean {
  return inDesktopApp() && !inMobileApp();
}

export function nativeNoticeLine(mac: boolean): string {
  return `Markhor tells you on this ${mac ? "Mac" : "computer"} when a chat needs you.`;
}

export function currentNativeNoticeLine(): string {
  return nativeNoticeLine(IS_MAC);
}
