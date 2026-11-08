import { readExact, readOptionalFlag } from "../contract-reader.ts";
import {
  readDeviceList,
  readPairingLink,
  type NewPairingLink,
  type RenameDevice,
  type RevokeDevice,
  type SetDeviceSwitch,
} from "./device-contract.ts";

/* client only sends these; tests read fixtures */
function readRenameDevice(value: unknown): RenameDevice {
  return { name: readExact(value, "rename_device", ["name"]).str("name") };
}

function readSetDeviceSwitch(value: unknown): SetDeviceSwitch {
  return { enabled: readExact(value, "set_device_switch", ["enabled"]).bool("enabled") };
}

function readRevokeDevice(value: unknown): RevokeDevice {
  const body = readExact(value, "revoke_device", [], ["confirm_self"]);

  return { confirm_self: readOptionalFlag(body, "confirm_self") };
}

function readNewPairingLink(value: unknown): NewPairingLink {
  return { name: readExact(value, "new_pairing_link", ["name"]).str("name") };
}

export const DEVICE_READERS: Record<string, (value: unknown) => unknown> = {
  "device-list.json": readDeviceList,
  "device-rename.json": readRenameDevice,
  "device-revoke.json": readRevokeDevice,
  "device-switch.json": readSetDeviceSwitch,
  "device-pairing-link-new.json": readNewPairingLink,
  "device-pairing-link.json": readPairingLink,
};

export const DEVICE_OPTIONAL: Record<string, readonly string[]> = {
  "device-list.json": ["kind", "last_seen_unix", "preview"],
  "device-revoke.json": ["confirm_self"],
};
