import { SHELVE_AFTER, type ShelveAfter } from "../../contract/cache/shelf-contract.ts";
import { createEnumSetting } from "../../feel/feel-enum-setting.ts";

export { SHELVE_AFTER, type ShelveAfter };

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

/* the shelf choices as one value */
export type ShelfValue = { after: ShelveAfter; keepOpenPrs: boolean };

export const SHELF_DEFAULT: ShelfValue = { after: "3", keepOpenPrs: true };

export function sameShelf(left: ShelfValue, right: ShelfValue): boolean {
  return left.after === right.after && left.keepOpenPrs === right.keepOpenPrs;
}

/* first paint copy of the server's value */
export function readLocalShelf(): ShelfValue {
  return {
    after: shelveAfterSetting.get(),
    keepOpenPrs: keepOpenPrsSetting.get() === "on",
  };
}

export function writeLocalShelf(next: ShelfValue): boolean {
  const now = readLocalShelf();
  const after = now.after === next.after || shelveAfterSetting.set(next.after);
  const open =
    now.keepOpenPrs === next.keepOpenPrs || keepOpenPrsSetting.set(next.keepOpenPrs ? "on" : "off");

  return after && open;
}
