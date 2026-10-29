import type { DeviceList } from "../../contract/device-contract.ts";

export function canEditWorktreeSettings(
  devices: Pick<DeviceList, "can_manage"> | undefined,
): boolean {
  return devices?.can_manage === true;
}
