import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { AppSession } from "../app/app-session.ts";
import type { DeviceInfo, DeviceList } from "../contract/workspace/device-contract.ts";
import { devicesKey } from "../environments/env-query-keys.ts";
import { createGate } from "./device-gate.ts";

export type DeviceActions = {
  /* the device id being changed, or null */
  busy: string | null;
  problem: string | null;
  rename(device: DeviceInfo, name: string): Promise<boolean>;
  switchTerminal(device: DeviceInfo, enabled: boolean): Promise<boolean>;
  switchPreview(device: DeviceInfo, enabled: boolean): Promise<boolean>;
  switchHub(device: DeviceInfo, enabled: boolean): Promise<boolean>;
  revoke(device: DeviceInfo): Promise<boolean>;
};

/* one change at a time across all rows */
export function useDeviceActions(session: AppSession): DeviceActions {
  const client = useQueryClient();
  const [busy, setBusy] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [gate] = useState(createGate);
  const key = devicesKey(session.environment.key);

  async function attempt(call: () => Promise<ApiResult<DeviceList>>): Promise<boolean> {
    try {
      client.setQueryData(key, await apiValue(session, call()));

      return true;
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
      /* refetch so partly done changes show */
      void client.invalidateQueries({ queryKey: key });

      return false;
    }
  }

  async function change(
    device: DeviceInfo,
    call: () => Promise<ApiResult<DeviceList>>,
  ): Promise<boolean> {
    const gated = await gate.run(async () => {
      setBusy(device.device_id);
      setProblem(null);

      try {
        return await attempt(call);
      } finally {
        setBusy(null);
      }
    });

    return gated.ran && gated.value;
  }

  const { api } = session;

  return {
    busy,
    problem,
    rename: (device, name) => change(device, () => api.renameDevice(device.device_id, { name })),
    switchTerminal: (device, enabled) =>
      change(device, () => api.switchDeviceTerminal(device.device_id, { enabled })),
    switchPreview: (device, enabled) =>
      change(device, () => api.switchDevicePreview(device.device_id, { enabled })),
    switchHub: (device, enabled) =>
      change(device, () => api.switchDeviceHub(device.device_id, { enabled })),
    async revoke(device) {
      const done = await change(device, () =>
        api.revokeDevice(device.device_id, { confirm_self: device.current }),
      );

      if (done && device.current) {
        session.reportUnauthorized();
      }

      return done;
    },
  };
}
