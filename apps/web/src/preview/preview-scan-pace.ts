import type { PreviewServers, PreviewSlots } from "../contract/preview-contract.ts";

export type PreviewScan = { servers: PreviewServers; slots: PreviewSlots };

export const SCAN_EVERY_MS = 2_000;

export const IDLE_SCAN_MS = 8_000;

const EMPTY_SCANS_BEFORE_IDLE = 2;

export type ScanPace = {
  observe(scan: PreviewScan): void;
  /* pane opened or the user acted */
  reset(): void;
  intervalMs(): number;
};

function isEmpty(scan: PreviewScan): boolean {
  return scan.servers.servers.length === 0 && scan.slots.slots.length === 0;
}

/* a pane with nothing to show polls slower until something appears */
export function createScanPace(): ScanPace {
  let emptyRun = 0;

  return {
    observe(scan) {
      emptyRun = isEmpty(scan) ? emptyRun + 1 : 0;
    },
    reset() {
      emptyRun = 0;
    },
    intervalMs: () => (emptyRun >= EMPTY_SCANS_BEFORE_IDLE ? IDLE_SCAN_MS : SCAN_EVERY_MS),
  };
}
