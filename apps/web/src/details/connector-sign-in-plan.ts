import { isLocalEnvironment } from "../file-links/editor-site.ts";

export const POPUP_BLOCKED = "Allow pop-ups to sign in";

export const REMOTE_HINT =
  "Sign in from the Markhor computer: open this chat there and press Authenticate";

/* the callback lands on the host's loopback */
export function onHost(envKey: string): boolean {
  return isLocalEnvironment(envKey);
}

/* the desktop shell opens the real URL later; a tab needs a blank first */
export function startDecision(input: { desktop: boolean; blankTab: boolean }): "start" | "blocked" {
  return input.desktop || input.blankTab ? "start" : "blocked";
}
