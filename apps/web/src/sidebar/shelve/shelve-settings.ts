import { createEnumSetting } from "../../feel/feel-enum-setting.ts";

export const SETTLE_DAYS = ["1", "3", "7", "14"] as const;

export type SettleDays = (typeof SETTLE_DAYS)[number];

export const settleDaysSetting = createEnumSetting("markhor.sidebar.settle-days", SETTLE_DAYS, "3");

export function settleAfterMs(days: SettleDays): number {
  return Number(days) * 24 * 60 * 60 * 1000;
}
