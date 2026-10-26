import { useSyncExternalStore } from "react";

import { createDeviceStore } from "../settings/device-setting-store.ts";
import { deviceStorage } from "../settings/device-storage.ts";
import { loadSpeed, saveSpeed, type LoadedSpeed } from "./voice-speed.ts";

/* a blocked store still changes the speed for this session */
let unsaved: number | null = null;

const store = createDeviceStore<LoadedSpeed>(() => {
  const loaded = loadSpeed(deviceStorage());

  return unsaved === null ? loaded : { speed: unsaved, problem: loaded.problem };
});

export function currentSpeed(): number {
  return store.get().speed;
}

export function useSpeed(): LoadedSpeed {
  return useSyncExternalStore(store.subscribe, store.get);
}

/* false when this device would not keep it */
export function changeSpeed(speed: number): boolean {
  const saved = saveSpeed(deviceStorage(), speed);

  unsaved = saved ? null : speed;
  store.refresh();

  return saved;
}
