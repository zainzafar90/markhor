import { settingRow } from "../settings-row-spec.ts";

export const W24_ROWS = [
  settingRow(
    "general",
    "Follow-up behaviour",
    "steer queue message while running default",
    async () => {
      const { saveSteerMode } = await import("../../../steer/steer-mode.ts");
      const { deviceStorage } = await import("../../device-storage.ts");

      return saveSteerMode(deviceStorage(), "queue");
    },
  ),
];
