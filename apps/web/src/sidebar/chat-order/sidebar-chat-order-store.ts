import { useSyncExternalStore } from "react";

import { createDeviceStore, readKey, writeKey } from "../../settings/device-setting-store.ts";
import { deviceStorage } from "../../settings/device-storage.ts";
import { CHAT_ORDER_KEY, parseChatOrder } from "./sidebar-chat-order.ts";

const store = createDeviceStore(() => parseChatOrder(readKey(deviceStorage(), CHAT_ORDER_KEY)));

/* false when the device refused to save */
export function saveChatOrder(ids: readonly string[]): boolean {
  const saved = writeKey(
    deviceStorage(),
    CHAT_ORDER_KEY,
    ids.length === 0 ? null : JSON.stringify(ids),
  );

  store.refresh();

  return saved;
}

export function useChatOrder(): readonly string[] {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}
