import { attribute, decodeEntities, elements } from "./office-xml.ts";

export type DocxParagraph = { heading: number | null; text: string };

const MAX_PARAGRAPHS = 5000;

function headingLevel(paragraph: string): number | null {
  const style = elements(paragraph, "w:pStyle")[0];
  const value = style === undefined ? null : attribute(style.attrs, "w:val");
  const match = value === null ? null : /^heading\s?([1-6])$/i.exec(value);

  return match === null ? null : Number(match[1]);
}

function runsText(paragraph: string): string {
  const parts = paragraph.matchAll(/<w:t(?:\s[^>]*)?>([^<]*)<\/w:t>|<w:tab\s*\/>|<w:br\s*\/>/g);

  return [...parts]
    .map((part) => {
      if (part[1] !== undefined) {
        return decodeEntities(part[1]);
      }

      return part[0].startsWith("<w:tab") ? "\t" : "\n";
    })
    .join("");
}

export function docxParagraphs(xml: string): { items: DocxParagraph[]; more: boolean } {
  const all = elements(xml, "w:p");
  const items: DocxParagraph[] = [];

  for (const paragraph of all.slice(0, MAX_PARAGRAPHS)) {
    const text = runsText(paragraph.inner).trim();

    if (text !== "") {
      items.push({ heading: headingLevel(paragraph.inner), text });
    }
  }

  return { items, more: all.length > MAX_PARAGRAPHS };
}
