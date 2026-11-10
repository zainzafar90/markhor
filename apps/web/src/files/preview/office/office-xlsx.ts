import { attribute, decodeEntities, elements, textOf } from "./office-xml.ts";

export const SHEET_LIMITS = { maxRows: 500, maxColumns: 50, maxSheets: 5 };

export type SheetTable = {
  name: string;
  rows: string[][];
  moreRows: boolean;
  moreColumns: boolean;
};

export function sharedStrings(xml: string): string[] {
  return elements(xml, "si").map((item) => textOf(item.inner, "t"));
}

/* "AB12" gives column index 27 */
export function columnIndex(ref: string): number {
  const letters = /^[A-Z]+/.exec(ref.toUpperCase())?.[0] ?? "";
  let index = 0;

  for (const letter of letters) {
    index = index * 26 + letter.charCodeAt(0) - 64;
  }

  return index - 1;
}

function cellText(attrs: string, inner: string, strings: readonly string[]): string {
  const type = attribute(attrs, "t");

  if (type === "inlineStr") {
    return textOf(inner, "t");
  }

  const value = decodeEntities(elements(inner, "v")[0]?.inner ?? "");

  if (type === "s") {
    return strings[Number(value)] ?? "";
  }

  if (type === "b") {
    return value === "1" ? "TRUE" : "FALSE";
  }

  return value;
}

export function sheetTable(xml: string, strings: readonly string[], name: string): SheetTable {
  const { maxRows, maxColumns } = SHEET_LIMITS;
  const sourceRows = elements(xml, "row");
  const rows: string[][] = [];
  let moreColumns = false;

  for (const row of sourceRows.slice(0, maxRows)) {
    const cells: string[] = [];

    for (const cell of elements(row.inner, "c")) {
      const column = columnIndex(attribute(cell.attrs, "r") ?? "");

      if (column < 0 || column >= maxColumns) {
        moreColumns ||= column >= maxColumns && cellText(cell.attrs, cell.inner, strings) !== "";
        continue;
      }

      cells[column] = cellText(cell.attrs, cell.inner, strings);
    }

    rows.push(Array.from(cells, (value) => value ?? ""));
  }

  return { name, rows, moreRows: sourceRows.length > maxRows, moreColumns };
}

export type SheetRef = { name: string; path: string };

/* workbook order, resolved through rels */
export function sheetRefs(workbook: string, rels: string): SheetRef[] {
  const targets = new Map<string, string>();

  for (const rel of elements(rels, "Relationship")) {
    const id = attribute(rel.attrs, "Id");
    const target = attribute(rel.attrs, "Target");

    if (id !== null && target !== null) {
      targets.set(id, target.startsWith("/") ? target.slice(1) : `xl/${target}`);
    }
  }

  return elements(workbook, "sheet").flatMap((sheet) => {
    const id = attribute(sheet.attrs, "r:id");
    const path = id === null ? undefined : targets.get(id);

    return path === undefined ? [] : [{ name: attribute(sheet.attrs, "name") ?? path, path }];
  });
}
