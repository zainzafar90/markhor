import { useMemo, useState } from "react";

import { deviceStorage } from "../../../settings/device-storage.ts";
import { readKey, writeKey } from "../../../settings/device-setting-store.ts";
import { parseViewed, serializeViewed, viewedKey, withViewed } from "./pr-viewed.ts";

/* per device; draft schema lacks room */
export function usePrViewed(projectId: string, number: number, head: string) {
  const key = viewedKey(projectId, number);
  const identity = `${key}@${head}`;
  const [state, setState] = useState<{ identity: string; paths: Set<string> } | null>(null);
  /* project, PR or head changed: reload marks */
  const stored = useMemo(() => parseViewed(readKey(deviceStorage(), key), head), [key, head]);
  const paths = state?.identity === identity ? state.paths : stored;

  function mark(path: string, on: boolean): void {
    const next = withViewed(paths, path, on);

    setState({ identity, paths: next });
    writeKey(deviceStorage(), key, serializeViewed(head, next));
  }

  return { paths, mark };
}
