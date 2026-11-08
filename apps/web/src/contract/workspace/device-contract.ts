import { readExact, readUuid } from "../contract-reader.ts";

const DEVICE_KINDS = ["phone", "tablet", "computer", "hub"] as const;

export type DeviceKind = (typeof DEVICE_KINDS)[number];

/* never carries a token or its hash */
export type DeviceInfo = {
  device_id: string;
  name: string;
  kind: DeviceKind | null;
  paired_at_unix: number;
  last_seen_unix: number | null;
  terminal: boolean;
  /* absent from older servers, which never gated it */
  preview: boolean;
  hub: boolean;
  owner: boolean;
  /* the device that asked */
  current: boolean;
};

/* can_manage: asker is owner; others read only */
export type DeviceList = { environment_id: string; can_manage: boolean; devices: DeviceInfo[] };

export type RenameDevice = { name: string };

export type SetDeviceSwitch = { enabled: boolean };

/* confirm_self: needed to revoke the asking device */
export type RevokeDevice = { confirm_self: boolean };

export type NewPairingLink = { name: string };

export type PairingLink = {
  environment_id: string;
  code: string;
  expires_at_unix: number;
  ttl_secs: number;
};

const INFO_KEYS = [
  "device_id",
  "name",
  "paired_at_unix",
  "terminal",
  "hub",
  "owner",
  "current",
] as const;

function readDeviceInfo(value: unknown, path: string): DeviceInfo {
  const info = readExact(value, path, [...INFO_KEYS], ["kind", "last_seen_unix", "preview"]);

  return {
    device_id: info.str("device_id"),
    name: info.str("name"),
    kind: info.raw("kind") === undefined ? null : info.oneOf("kind", DEVICE_KINDS),
    paired_at_unix: info.uint("paired_at_unix"),
    last_seen_unix: info.raw("last_seen_unix") === undefined ? null : info.uint("last_seen_unix"),
    terminal: info.bool("terminal"),
    preview: info.raw("preview") === undefined ? true : info.bool("preview"),
    hub: info.bool("hub"),
    owner: info.bool("owner"),
    current: info.bool("current"),
  };
}

export function readDeviceList(value: unknown): DeviceList {
  const list = readExact(value, "device_list", ["environment_id", "can_manage", "devices"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    can_manage: list.bool("can_manage"),
    devices: list
      .list("devices")
      .map((item, index) => readDeviceInfo(item, `device_list.devices[${index}]`)),
  };
}

export function readPairingLink(value: unknown): PairingLink {
  const link = readExact(value, "pairing_link", [
    "environment_id",
    "code",
    "expires_at_unix",
    "ttl_secs",
  ]);

  return {
    environment_id: readUuid(link, "environment_id"),
    code: link.str("code"),
    expires_at_unix: link.uint("expires_at_unix"),
    ttl_secs: link.uint("ttl_secs"),
  };
}
