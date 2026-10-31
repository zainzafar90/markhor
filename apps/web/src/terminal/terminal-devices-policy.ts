import type { DeviceList } from "../contract/workspace/device-contract.ts";

/* server refuses non-owners; offer nothing to flip */
export function terminalSwitchesLocked(list: DeviceList | undefined): boolean {
  return list?.can_manage !== true;
}
