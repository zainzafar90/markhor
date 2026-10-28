import { createMockApi, type MockApi } from "./mock-api.ts";
import { quietBackground, seedDeckDemoMac } from "./mock-demo-deck.ts";
import { seedDemoMarks } from "./mock-demo-marks.ts";
import { seedMoveDemo } from "./mock-demo-move.ts";
import { seedMacDemo } from "./mock-demo-workspace.ts";

/* the second environment, and the hub peer "mac" that reaches it */
export function createDemoMac(vps: MockApi): MockApi {
  const mac = createMockApi({
    stepDelayMs: 50,
    latencyMs: 60,
    harnesses: ["claude", "codex", "pi"],
    home: "/Users/zain",
    devices: { owner: false },
  });

  seedMacDemo(mac);
  seedDeckDemoMac(mac);
  vps.hub.peers.set("mac", mac.server.journal);
  seedMoveDemo(vps, mac);
  seedDemoMarks(mac);
  quietBackground(mac);
  quietBackground(vps);

  return mac;
}
