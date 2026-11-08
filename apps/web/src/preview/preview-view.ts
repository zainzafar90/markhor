import type { PreviewSlot } from "../contract/workspace/preview-contract.ts";

export type PreviewView =
  | { kind: "idle" }
  | { kind: "opening"; port: number }
  | { kind: "confirm"; port: number; path: string }
  | { kind: "open"; slot: PreviewSlot; frame: string; path: string; shown: number }
  | { kind: "off" }
  | { kind: "failed"; message: string };
