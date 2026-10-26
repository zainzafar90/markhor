import assert from "node:assert/strict";
import { test } from "node:test";

import {
  createScanPace,
  IDLE_SCAN_MS,
  SCAN_EVERY_MS,
  type PreviewScan,
} from "./preview-scan-pace.ts";

const ENV = "01920000-0000-7000-8000-00000000e001";

const EMPTY: PreviewScan = {
  servers: { environment_id: ENV, gateway: "ready", servers: [] },
  slots: { environment_id: ENV, slots: [] },
};

const FOUND: PreviewScan = {
  servers: {
    environment_id: ENV,
    gateway: "ready",
    servers: [{ port: 5173, label: "vite" }],
  },
  slots: EMPTY.slots,
};

test("two empty scans slow the poll, a found server speeds it up", () => {
  const pace = createScanPace();

  pace.observe(EMPTY);
  assert.equal(pace.intervalMs(), SCAN_EVERY_MS);

  pace.observe(EMPTY);
  assert.equal(pace.intervalMs(), IDLE_SCAN_MS);

  pace.observe(FOUND);
  assert.equal(pace.intervalMs(), SCAN_EVERY_MS);
});

test("a reset returns to the fast poll", () => {
  const pace = createScanPace();

  pace.observe(EMPTY);
  pace.observe(EMPTY);
  pace.reset();

  assert.equal(pace.intervalMs(), SCAN_EVERY_MS);
});
