import { useCallback, useMemo, useState } from "react";

import {
  pickerView,
  startKey,
  type MoreRows,
  type PickerEntry,
  type PickerRow,
  type PickerView,
} from "./model-picker-sections.ts";

export type PickerNav = {
  query: string;
  view: PickerView;
  activeIndex: number;
  active: PickerEntry | null;
  setQuery(query: string): void;
  select(key: string): void;
  moveTo(index: number): void;
};

/* the query and the highlighted row; the highlight follows its key */
export function useModelPickerNav(
  rows: readonly PickerRow[],
  agent: string,
  more: readonly MoreRows[],
): PickerNav {
  const [query, setQueryState] = useState("");
  const [picked, setPicked] = useState<string | null>(null);
  const view = useMemo(() => pickerView(rows, agent, query, more), [rows, agent, query, more]);
  const { flat } = view;
  const key = flat.some((entry) => entry.key === picked) ? picked : startKey(flat, query);
  const activeIndex = flat.findIndex((entry) => entry.key === key);

  const setQuery = useCallback((next: string) => {
    setQueryState(next);
    setPicked(null);
  }, []);

  const moveTo = useCallback((index: number) => setPicked(flat[index]?.key ?? null), [flat]);

  return {
    query,
    view,
    activeIndex,
    active: flat[activeIndex] ?? null,
    setQuery,
    select: setPicked,
    moveTo,
  };
}
