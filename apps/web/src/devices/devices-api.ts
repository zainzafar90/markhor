import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readDeviceList,
  readPairingLink,
  type DeviceList,
  type NewPairingLink,
  type PairingLink,
  type RenameDevice,
  type RevokeDevice,
  type SetDeviceSwitch,
} from "../contract/workspace/device-contract.ts";

/* changes return the current list */
export type DevicesApi = {
  getDevices(): Promise<ApiResult<DeviceList>>;
  renameDevice(deviceId: string, body: RenameDevice): Promise<ApiResult<DeviceList>>;
  switchDeviceTerminal(deviceId: string, body: SetDeviceSwitch): Promise<ApiResult<DeviceList>>;
  switchDevicePreview(deviceId: string, body: SetDeviceSwitch): Promise<ApiResult<DeviceList>>;
  switchDeviceHub(deviceId: string, body: SetDeviceSwitch): Promise<ApiResult<DeviceList>>;
  revokeDevice(deviceId: string, body: RevokeDevice): Promise<ApiResult<DeviceList>>;
  createPairingLink(body: NewPairingLink): Promise<ApiResult<PairingLink>>;
};

function devicePath(deviceId: string, action: string): string {
  return `/v1/devices/${encodeURIComponent(deviceId)}/${action}`;
}

export function createHttpDevicesApi(call: HttpCall): DevicesApi {
  const list = json(readDeviceList);

  return {
    getDevices: () => call("GET", "/v1/devices", list),
    renameDevice: (id, body) => call("POST", devicePath(id, "rename"), list, body),
    switchDeviceTerminal: (id, body) => call("POST", devicePath(id, "terminal"), list, body),
    switchDevicePreview: (id, body) => call("POST", devicePath(id, "preview"), list, body),
    switchDeviceHub: (id, body) => call("POST", devicePath(id, "hub"), list, body),
    revokeDevice: (id, body) => call("POST", devicePath(id, "revoke"), list, body),
    createPairingLink: (body) =>
      call("POST", "/v1/devices/pairing-links", json(readPairingLink), body),
  };
}
