import { useMemo } from "react";

import type { ShelveRule } from "./shelve-rule.ts";
import { keepOpenPrsSetting, shelveAfterMs, shelveAfterSetting } from "./shelve-settings.ts";

/* this device's copy of the server's choices */
export function useShelveRule(): ShelveRule {
  const after = shelveAfterSetting.use();
  const keepOpenPrs = keepOpenPrsSetting.use() === "on";

  return useMemo(() => ({ afterMs: shelveAfterMs(after), keepOpenPrs }), [after, keepOpenPrs]);
}
