import type { TransferView } from "../contract/transfer/transfer-contract.ts";
import type { Machine } from "../contract/transfer/transfer-machine-contract.ts";
import type { MockJournal } from "./mock-journal.ts";

/* the title picks the path, the way "/fail" does for a run */
export type MoveOutcome = "commit" | "fail" | "unknown" | "unknown_then_commit";

export type MockTransfer = {
  view: TransferView;
  sourceName: string;
  targetName: string;
  outcome: MoveOutcome;
  timers: Set<ReturnType<typeof setTimeout>>;
};

/* the page's own mock server is the hub; peers are other mock servers */
export type MockHub = {
  localName: string;
  stepMs: number;
  peers: Map<string, MockJournal>;
  transfers: Map<string, MockTransfer>;
};

export const DEFAULT_MOVE_STEP_MS = 700;

export type MockHubOptions = { hubName?: string; moveStepMs?: number };

export function createMockHub(options: MockHubOptions): MockHub {
  const localName = options.hubName ?? "vps";
  const stepMs = options.moveStepMs ?? DEFAULT_MOVE_STEP_MS;

  return { localName, stepMs, peers: new Map(), transfers: new Map() };
}

export function moveOutcome(title: string): MoveOutcome {
  if (title.includes("/move-unknown-then-ok")) {
    return "unknown_then_commit";
  }

  if (title.includes("/move-unknown")) {
    return "unknown";
  }

  return title.includes("/move-fail") ? "fail" : "commit";
}

export function targetOffline(title: string): boolean {
  return title.includes("/move-offline");
}

export function journalOf(hub: MockHub, local: MockJournal, machine: Machine): MockJournal | null {
  return machine.kind === "local" ? local : (hub.peers.get(machine.peer_id) ?? null);
}

export function nameOf(hub: MockHub, machine: Machine): string {
  return machine.kind === "local" ? hub.localName : machine.peer_id;
}
