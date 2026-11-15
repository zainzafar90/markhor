import { useMemo } from "react";

import { useKeptChats } from "./shelve-keep-store.ts";
import type { ShelveRule } from "./shelve-rule.ts";
import { keepOpenPrsSetting, shelveAfterMs, shelveAfterSetting } from "./shelve-settings.ts";

export function useShelveRule(): ShelveRule {
  const after = shelveAfterSetting.use();
  const keepOpenPrs = keepOpenPrsSetting.use() === "on";
  const kept = useKeptChats();

  return useMemo(
    () => ({ afterMs: shelveAfterMs(after), keepOpenPrs, kept }),
    [after, keepOpenPrs, kept],
  );
}
