import type { MenuItem } from "../../ui/menu.tsx";
import { modelIdProblem } from "../model-choices.ts";
import { rankBy } from "./model-picker-search.ts";

const MODEL_PREFIX = "model:";

export type PickerRow = {
  id: string;
  label: string;
  hint: string | null;
  current: boolean;
  star: NonNullable<MenuItem["toggle"]> | null;
  pick(shift: boolean): void;
};

export type UseIdRow = { id: string; problem: string | null };

export type RowEntry = { kind: "row"; key: string; row: PickerRow };

export type PickerEntry = RowEntry | { kind: "use"; key: string; use: UseIdRow };

export type PickerSection = { key: string; label: string; entries: RowEntry[] };

export type PickerNote = { text: string; retry: boolean };

export type PickerView = { sections: PickerSection[]; flat: PickerEntry[] };

/* only the model rows; compare and notes live elsewhere */
export function rowsFromItems(items: readonly MenuItem[]): PickerRow[] {
  return items
    .filter((item) => item.id.startsWith(MODEL_PREFIX))
    .map((item) => ({
      id: item.id.slice(MODEL_PREFIX.length),
      label: item.label,
      hint: item.hint ?? null,
      current: item.checked === true,
      star: item.toggle ?? null,
      pick: (shift) => (shift && item.shiftRun ? item.shiftRun() : item.run()),
    }));
}

/* a typed id that is not listed; an invalid one shows only when nothing matched */
export function unlistedIdRow(
  query: string,
  rows: readonly PickerRow[],
  matched: number,
): UseIdRow | null {
  const id = query.trim();

  if (id === "" || rows.some((row) => row.id === id)) {
    return null;
  }

  const problem = modelIdProblem(id);

  return problem === null || matched === 0 ? { id, problem } : null;
}

function section(key: string, label: string, rows: PickerRow[], query: string): PickerSection {
  const entries = rankBy(rows, query).map((row): RowEntry => ({
    kind: "row",
    key: `row:${row.id}`,
    row,
  }));

  return { key, label, entries };
}

/* favourites, then the agent; default leads its own section */
export function pickerView(rows: readonly PickerRow[], agent: string, query: string): PickerView {
  const starred = rows.filter((row) => row.star?.pressed === true);
  const rest = rows.filter((row) => row.star?.pressed !== true);
  const sections = [
    section("favourites", "Favourites", starred, query),
    section("agent", agent, rest, query),
  ].filter((each) => each.entries.length > 0);
  const flat: PickerEntry[] = sections.flatMap((each) => each.entries);
  const use = unlistedIdRow(query, rows, flat.length);

  if (use !== null) {
    flat.push({ kind: "use", key: "use-id", use });
  }

  return { sections, flat };
}

/* no query: the current model; typing starts at the best match */
export function startKey(flat: readonly PickerEntry[], query: string): string | null {
  const current = flat.find((entry) => entry.kind === "row" && entry.row.current);

  return (query === "" ? current : undefined)?.key ?? flat[0]?.key ?? null;
}
