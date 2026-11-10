import type { OfficeKind } from "./office-kind.ts";
import { docxParagraphs, type DocxParagraph } from "./office-docx.ts";
import { capSlides, slideLines, slideNumber } from "./office-pptx.ts";
import {
  SHEET_LIMITS,
  sharedStrings,
  sheetRefs,
  sheetTable,
  type SheetTable,
} from "./office-xlsx.ts";
import { OfficeError, unzipWanted } from "./office-zip.ts";

export type OfficeText =
  | { kind: "docx"; paragraphs: DocxParagraph[]; more: boolean }
  | { kind: "xlsx"; sheets: SheetTable[]; moreSheets: boolean }
  | { kind: "pptx"; slides: string[][]; more: boolean };

const decoder = new TextDecoder("utf-8", { fatal: false });

function entry(files: Map<string, Uint8Array>, name: string): string {
  const bytes = files.get(name);

  if (bytes === undefined) {
    throw new OfficeError("This file is missing parts a preview needs.");
  }

  return decoder.decode(bytes);
}

function docx(bytes: Uint8Array): OfficeText {
  const files = unzipWanted(bytes, (name) => name === "word/document.xml");
  const { items, more } = docxParagraphs(entry(files, "word/document.xml"));

  return { kind: "docx", paragraphs: items, more };
}

function xlsx(bytes: Uint8Array): OfficeText {
  const files = unzipWanted(
    bytes,
    (name) =>
      name === "xl/workbook.xml" ||
      name === "xl/_rels/workbook.xml.rels" ||
      name === "xl/sharedStrings.xml" ||
      /^xl\/worksheets\/[^/]+\.xml$/.test(name),
  );
  const refs = sheetRefs(
    entry(files, "xl/workbook.xml"),
    entry(files, "xl/_rels/workbook.xml.rels"),
  );
  const strings = files.has("xl/sharedStrings.xml")
    ? sharedStrings(entry(files, "xl/sharedStrings.xml"))
    : [];
  const sheets = refs
    .filter((ref) => files.has(ref.path))
    .slice(0, SHEET_LIMITS.maxSheets)
    .map((ref) => sheetTable(entry(files, ref.path), strings, ref.name));

  return { kind: "xlsx", sheets, moreSheets: refs.length > SHEET_LIMITS.maxSheets };
}

function pptx(bytes: Uint8Array): OfficeText {
  const files = unzipWanted(bytes, (name) => slideNumber(name) !== null);
  const ordered = [...files.keys()].toSorted(
    (a, b) => (slideNumber(a) ?? 0) - (slideNumber(b) ?? 0),
  );
  const { slides, more } = capSlides(ordered.map((name) => slideLines(entry(files, name))));

  return { kind: "pptx", slides, more };
}

export function extractOffice(kind: OfficeKind, bytes: Uint8Array): OfficeText {
  if (kind === "docx") {
    return docx(bytes);
  }

  return kind === "xlsx" ? xlsx(bytes) : pptx(bytes);
}
