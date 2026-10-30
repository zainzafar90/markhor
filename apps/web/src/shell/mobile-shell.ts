import { shellGlobal } from "./shell-global.ts";

export type MobileShell = {
  mobile: true;
  readToken(): Promise<string | null>;
  storeToken(token: string | null): Promise<void>;
};

export function inMobileApp(): boolean {
  if (typeof window === "undefined") {
    return false;
  }

  const shell: unknown = shellGlobal();

  return typeof shell === "object" && shell !== null && Reflect.get(shell, "mobile") === true;
}

export function mobileShell(): MobileShell | null {
  if (!inMobileApp()) {
    return null;
  }

  const shell: unknown = shellGlobal();

  if (
    typeof shell !== "object" ||
    shell === null ||
    typeof Reflect.get(shell, "readToken") !== "function" ||
    typeof Reflect.get(shell, "storeToken") !== "function"
  ) {
    throw new Error("The mobile credential bridge is unavailable. Reopen the app.");
  }

  return shell as MobileShell;
}

export const MOBILE_PAIRING_DISABLED =
  "Additional servers are unavailable in the mobile app until secure pairing is supported.";
