import { firstFrom, indexOf, refAt, type MatchList, type ViewportStart } from "./find-matches.ts";
import type { FindView } from "./find-types.ts";

export function recountSelection(
  view: FindView,
  list: MatchList,
  start: ViewportStart | null,
): Pick<FindView, "list" | "current" | "shown"> {
  const index = view.current === null ? firstFrom(list, start) : indexOf(list, view.current);
  const current = refAt(list, index ?? -1);
  const unchanged = current?.ordinal === view.current?.ordinal && current?.k === view.current?.k;

  return { list, current, shown: view.shown && unchanged };
}
