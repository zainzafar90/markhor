import { useEffect, type RefObject } from "react";

import { useFlag } from "../../markdown/rich/rich-flag-store.ts";
import type { PreviewScan } from "../preview-scan-pace.ts";
import type { TrailStop } from "../preview-trail.ts";
import { autoOpenStop } from "./preview-auto-open.ts";
import { loneHoldFlag } from "./preview-flags.ts";
import { useHome } from "./preview-home-store.ts";

/* opens the home server, else a lone one, once idle */
export function usePreviewAutoOpen(
  scan: PreviewScan | undefined,
  idle: boolean,
  dismissed: RefObject<boolean>,
  visit: (stop: TrailStop, confirmed: boolean) => void,
): void {
  const hold = useFlag(loneHoldFlag);
  const found = scan?.servers.servers ?? [];
  const lone = found.length === 1 && scan?.slots.slots.length === 0 ? found[0] : undefined;
  const stop = autoOpenStop(
    useHome(),
    found.map((server) => server.port),
    hold ? null : (lone?.port ?? null),
  );
  const port = stop?.port ?? null;
  const path = stop?.path ?? "/";

  useEffect(() => {
    if (idle && port !== null && !dismissed.current) {
      visit({ port, path }, false);
    }
  }, [idle, port, path, dismissed, visit]);
}
