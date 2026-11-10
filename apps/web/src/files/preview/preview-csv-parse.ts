export type CsvLimits = { maxRows: number; maxColumns: number };

export type CsvTable = { rows: string[][]; moreRows: boolean; moreColumns: boolean };

export function delimiterFor(path: string): string {
  return path.toLowerCase().endsWith(".tsv") ? "\t" : ",";
}

export function parseDelimited(text: string, delimiter: string, limits: CsvLimits): CsvTable {
  const source = text.startsWith("﻿") ? text.slice(1) : text;
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = "";
  let quoted = false;
  let started = false;
  let moreColumns = false;

  function endCell(): void {
    if (row.length < limits.maxColumns) {
      row.push(cell);
    } else {
      moreColumns = true;
    }

    cell = "";
    started = false;
  }

  function endRow(): void {
    endCell();
    rows.push(row);
    row = [];
  }

  for (let index = 0; index < source.length; index += 1) {
    const char = source.charAt(index);

    if (quoted) {
      if (char !== '"') {
        cell += char;
      } else if (source.charAt(index + 1) === '"') {
        cell += '"';
        index += 1;
      } else {
        quoted = false;
      }

      continue;
    }

    if (char === '"' && !started) {
      quoted = true;
      started = true;
    } else if (char === delimiter) {
      endCell();
    } else if (char === "\n" || char === "\r") {
      if (char === "\r" && source.charAt(index + 1) === "\n") {
        index += 1;
      }

      if (row.length > 0 || started || cell !== "") {
        endRow();
      }

      if (rows.length >= limits.maxRows) {
        return { rows, moreRows: source.slice(index + 1).trim() !== "", moreColumns };
      }
    } else {
      cell += char;
      started = true;
    }
  }

  if (row.length > 0 || started || cell !== "") {
    endRow();
  }

  return { rows, moreRows: false, moreColumns };
}
