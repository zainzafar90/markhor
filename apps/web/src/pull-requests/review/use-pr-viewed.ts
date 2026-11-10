import { useState } from "react";

import { deviceStorage } from "../../settings/device-storage.ts";
import { readKey, writeKey } from "../../settings/device-setting-store.ts";
import { parseViewed, serializeViewed, viewedKey, withViewed } from "./pr-viewed.ts";

/* per device: the draft schema has no room for it */
export function usePrViewed(projectId: string, number: number, head: string) {
  const key = viewedKey(projectId, number);
  const [paths, setPaths] = useState(() => parseViewed(readKey(deviceStorage(), key), head));

  function mark(path: string, on: boolean): void {
    const next = withViewed(paths, path, on);

    setPaths(next);
    writeKey(deviceStorage(), key, serializeViewed(head, next));
  }

  return { paths, mark };
}
