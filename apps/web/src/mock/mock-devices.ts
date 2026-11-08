import type { ApiResult } from "../api/api-result.ts";
import type { DeviceInfo, DeviceList, PairingLink } from "../contract/workspace/device-contract.ts";
import type { DevicesApi } from "../devices/devices-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const LINK_TTL_SECS = 600;
const LINK_BURST = 5;
const NAME_MAX = 64;

export type MockDevicesOptions = {
  /* false: asker is a link-paired device */
  owner: boolean;
};

/* ?devices=guest shows the read-only view */
export function defaultDevices(): MockDevicesOptions {
  const search = globalThis.location?.search ?? "";

  return { owner: new URLSearchParams(search).get("devices") !== "guest" };
}

const nowSecs = (): number => Math.floor(Date.now() / 1_000);

function seedRows(): DeviceInfo[] {
  const now = nowSecs();
  const base = {
    terminal: false,
    preview: false,
    hub: false,
    kind: null,
    last_seen_unix: null,
    current: false,
  };

  return [
    {
      ...base,
      device_id: "a1b2c3d4e5f6",
      name: "macbook-pro",
      kind: "computer",
      owner: true,
      terminal: true,
      paired_at_unix: now - 86_400 * 41,
      last_seen_unix: now,
    },
    {
      ...base,
      device_id: "0f1e2d3c4b5a",
      name: "iphone-zain",
      kind: "phone",
      owner: true,
      paired_at_unix: now - 86_400 * 9,
      last_seen_unix: now - 140,
    },
    {
      ...base,
      device_id: "9a8b7c6d5e4f",
      name: "ipad",
      kind: "tablet",
      owner: false,
      paired_at_unix: now - 86_400 * 3,
      last_seen_unix: now - 86_400 * 2,
    },
    {
      ...base,
      device_id: "5f4e3d2c1b0a",
      name: "mac-hub",
      kind: "hub",
      owner: false,
      hub: true,
      paired_at_unix: now - 86_400 * 20,
      last_seen_unix: now - 30,
    },
    {
      ...base,
      device_id: "c0ffee123456",
      name: "old-laptop",
      owner: false,
      paired_at_unix: now - 86_400 * 120,
    },
  ];
}

function randomCode(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));

  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function validName(name: string): boolean {
  const trimmed = name.trim();

  return trimmed.length > 0 && trimmed.length <= NAME_MAX;
}

/* same rules the server holds */
export function mockDevicesApi(
  journal: MockJournal,
  read: Run,
  write: Run,
  options: MockDevicesOptions,
): DevicesApi {
  const currentId = options.owner ? "a1b2c3d4e5f6" : "9a8b7c6d5e4f";
  let rows = seedRows().map((row) => ({ ...row, current: row.device_id === currentId }));
  let linksLeft = LINK_BURST;

  const list = (): DeviceList => ({
    environment_id: journal.environmentId,
    can_manage: options.owner,
    devices: rows,
  });
  const refuse = (): ApiResult<never> =>
    rejection(journal, "owner_only", "only an owner device may change devices");
  const missing = (): ApiResult<never> => rejection(journal, "not_found", "no such device");

  function change(deviceId: string, edit: (row: DeviceInfo) => DeviceInfo): ApiResult<DeviceList> {
    if (!options.owner) {
      return refuse();
    }

    if (!rows.some((row) => row.device_id === deviceId)) {
      return missing();
    }

    rows = rows.map((row) => (row.device_id === deviceId ? edit(row) : row));

    return ok(200, list());
  }

  return {
    getDevices: () => read(() => ok(200, list())),
    renameDevice: (id, body) =>
      write(() =>
        validName(body.name)
          ? change(id, (row) => ({ ...row, name: body.name.trim() }))
          : rejection(journal, "invalid", "device name must be 1 to 64 printable characters"),
      ),
    switchDeviceTerminal: (id, body) =>
      write(() => change(id, (row) => ({ ...row, terminal: body.enabled }))),
    switchDevicePreview: (id, body) =>
      write(() => change(id, (row) => ({ ...row, preview: body.enabled }))),
    switchDeviceHub: (id, body) =>
      write(() =>
        change(id, (row) => ({ ...row, hub: body.enabled, kind: body.enabled ? "hub" : null })),
      ),
    revokeDevice: (id, body) =>
      write(() => {
        const target = rows.find((row) => row.device_id === id);

        if (!options.owner) {
          return refuse();
        }

        if (!target) {
          return missing();
        }

        if (target.current && !body.confirm_self) {
          return rejection(
            journal,
            "confirm_required",
            "this is the device you are using; confirm to revoke it",
          );
        }

        if (target.owner && rows.filter((row) => row.owner).length === 1) {
          return rejection(
            journal,
            "last_owner",
            "this is the last owner device; make another device an owner first",
          );
        }

        rows = rows.filter((row) => row.device_id !== id);

        return ok(200, list());
      }),
    createPairingLink: (body) =>
      write((): ApiResult<PairingLink> => {
        if (!options.owner) {
          return refuse();
        }

        if (!validName(body.name)) {
          return rejection(journal, "invalid", "device name must be 1 to 64 printable characters");
        }

        if (linksLeft === 0) {
          return rejection(journal, "rate_limited", "too many pairing links; wait a little");
        }

        linksLeft -= 1;

        return ok(200, {
          environment_id: journal.environmentId,
          code: randomCode(),
          expires_at_unix: nowSecs() + LINK_TTL_SECS,
          ttl_secs: LINK_TTL_SECS,
        });
      }),
  };
}
