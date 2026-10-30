import { deviceStorage } from "../settings/device-storage.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { SteerMode } from "./steer-gate.ts";
import { saveSteerMode } from "./steer-mode.ts";

const MODES: readonly SteerMode[] = ["queue", "steer"];

function hintFor(mode: SteerMode, flip: string | null): string {
  const plain = mode === "queue" ? "queues" : "steers";
  const other = mode === "queue" ? "steers" : "queues";

  return flip === null ? `↩ ${plain}` : `↩ ${plain} · ${flip} ${other}`;
}

function choose(mode: SteerMode): void {
  if (!saveSteerMode(deviceStorage(), mode)) {
    console.warn("markhor: steer setting not saved");
  }
}

/* flip: the shortcut's real key names, null when unbound */
export function steerModeItems(
  current: SteerMode,
  flip: string | null,
  suffix: string,
): MenuItem[] {
  return MODES.map((mode) => ({
    id: `steer-mode:${mode}`,
    label: `${mode === "queue" ? "Queue" : "Steer"}${suffix}`,
    hint: hintFor(mode, flip),
    checked: mode === current,
    run: () => choose(mode),
  }));
}
