import { useSyncExternalStore } from "react";

import { hasNativeNotices } from "../notifications/notify-native.ts";
import { PHONE_MAX_PX } from "../shell/use-shell-width.ts";
import type { FlowKind } from "./onboarding-steps.ts";

const PHONE_QUERY = `(max-width: ${PHONE_MAX_PX}px) and (hover: none) and (pointer: coarse)`;

function subscribe(listener: () => void): () => void {
  const list = window.matchMedia(PHONE_QUERY);

  list.addEventListener("change", listener);
  return () => list.removeEventListener("change", listener);
}

/* a narrow touch screen; a narrow desktop window keeps the desktop flow */
export function useFlowKind(): FlowKind {
  const phone = useSyncExternalStore(subscribe, () => window.matchMedia(PHONE_QUERY).matches);

  return phone ? "phone" : "desktop";
}

export function canShowNotifications(): boolean {
  return typeof Notification !== "undefined" || hasNativeNotices();
}
