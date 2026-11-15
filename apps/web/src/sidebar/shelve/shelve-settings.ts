import { createEnumSetting } from "../../feel/feel-enum-setting.ts";

export const SHELVE_AFTER = ["1", "3", "7", "14", "never"] as const;

export type ShelveAfter = (typeof SHELVE_AFTER)[number];

/* old key kept so saved choices survive */
export const shelveAfterSetting = createEnumSetting(
  "markhor.sidebar.settle-days",
  SHELVE_AFTER,
  "3",
);

export const keepOpenPrsSetting = createEnumSetting(
  "markhor.shelve.keep-open-prs",
  ["on", "off"] as const,
  "on",
);

const DAY_MS = 24 * 60 * 60 * 1000;

/* never is an infinite wait */
export function shelveAfterMs(after: ShelveAfter): number {
  return after === "never" ? Number.POSITIVE_INFINITY : Number(after) * DAY_MS;
}
