import type { DeviceList } from "../contract/workspace/device-contract.ts";

/* the server refuses non-owners, so offer them nothing to flip */
export function terminalSwitchesLocked(list: DeviceList | undefined): boolean {
  return list?.can_manage !== true;
}
