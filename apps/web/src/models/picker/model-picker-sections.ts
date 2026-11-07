import type { MenuItem } from "../../ui/menu.tsx";
import { modelIdProblem } from "../model-choices.ts";
import { menuItemModel } from "../model-menu-items.ts";
import { splitByRecency } from "./model-recency.ts";
import { rankBy } from "./model-picker-search.ts";

export type PickerRow = {
  id: string;
  label: string;
  hint: string | null;
  current: boolean;
  star: NonNullable<MenuItem["toggle"]> | null;
  disabled?: boolean;
  pick(shift: boolean): void;
};

export type UseIdRow = { id: string; problem: string | null };

export type RowEntry = { kind: "row"; key: string; row: PickerRow };

export type OlderEntry = { kind: "older"; key: string; count: number; open: boolean };

export type PickerEntry = RowEntry | OlderEntry | { kind: "use"; key: string; use: UseIdRow };

export type PickerSection = {
  key: string;
  label: string;
  entries: RowEntry[];
  older?: { toggle: OlderEntry; entries: RowEntry[] };
};

export type PickerNote = { text: string; retry: boolean };

export type PickerView = { sections: PickerSection[]; flat: PickerEntry[] };

/* model rows only; compare and notes elsewhere */
export function rowsFromItems(items: readonly MenuItem[]): PickerRow[] {
  return items.flatMap((item) => {
    const id = menuItemModel(item);

    return id === null
      ? []
      : [
          {
            id,
            label: item.label,
            hint: item.hint ?? null,
            current: item.checked === true,
            star: item.toggle ?? null,
            pick: (shift: boolean) => (shift && item.shiftRun ? item.shiftRun() : item.run()),
          },
        ];
  });
}

export function rowsFromSwitchItems(items: readonly MenuItem[]): PickerRow[] {
  return items.map((item) => ({
    id: item.id,
    label: item.label,
    /* blocked reason shows once, in the foot */
    hint: item.disabled === true ? null : (item.hint ?? null),
    current: false,
    star: null,
    disabled: item.disabled === true,
    pick: item.run,
  }));
}

export function pickerEntryDisabled(entry: PickerEntry): boolean {
  if (entry.kind === "older") {
    return false;
  }

  return entry.kind === "use" ? entry.use.problem !== null : entry.row.disabled === true;
}

/* typed unlisted id; invalid shows only without matches */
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

function entriesOf(rows: readonly PickerRow[]): RowEntry[] {
  return rows.map((row): RowEntry => ({ kind: "row", key: `row:${row.id}`, row }));
}

function section(key: string, label: string, rows: PickerRow[], query: string): PickerSection {
  return { key, label, entries: entriesOf(rankBy(rows, query)) };
}

/* typing shows every match flat */
function agentSection(
  rows: PickerRow[],
  label: string,
  query: string,
  open: boolean,
  olderIds: ReadonlySet<string>,
): PickerSection {
  if (query.trim() !== "") {
    return section("agent", label, rows, query);
  }

  const current = rows.filter((row) => !olderIds.has(row.id));
  const older = rows.filter((row) => olderIds.has(row.id));
  const base = section("agent", label, current, "");

  if (older.length === 0) {
    return base;
  }

  const toggle: OlderEntry = { kind: "older", key: "older-toggle", count: older.length, open };

  return { ...base, older: { toggle, entries: open ? entriesOf(older) : [] } };
}

function entriesIn(each: PickerSection): PickerEntry[] {
  return [...each.entries, ...(each.older ? [each.older.toggle, ...each.older.entries] : [])];
}

export type MoreRows = { key: string; label: string; rows: PickerRow[] };

/* favourites, the agent, then its other accounts */
export function pickerView(
  rows: readonly PickerRow[],
  agent: string,
  query: string,
  more: readonly MoreRows[] = [],
  olderOpen = false,
): PickerView {
  const starred = rows.filter((row) => row.star?.pressed === true);
  const rest = rows.filter((row) => row.star?.pressed !== true);
  /* recency reads the whole catalog, stars included */
  const olderIds = new Set(splitByRecency(rows).older.map((row) => row.id));
  const sections = [
    section("favourites", "Favourites", starred, query),
    agentSection(rest, agent, query, olderOpen, olderIds),
    ...more.map((each) => section(each.key, each.label, each.rows, query)),
  ].filter((each) => each.entries.length > 0);
  const flat: PickerEntry[] = sections.flatMap(entriesIn);
  const matched = flat.filter((entry) => entry.kind === "row").length;
  const use = rows.length === 0 ? null : unlistedIdRow(query, rows, matched);

  if (use !== null) {
    flat.push({ kind: "use", key: "use-id", use });
  }

  return { sections, flat };
}

/* no query: current model; typing picks best match */
export function startKey(flat: readonly PickerEntry[], query: string): string | null {
  const current = flat.find((entry) => entry.kind === "row" && entry.row.current);

  return (query === "" ? current : undefined)?.key ?? flat[0]?.key ?? null;
}
