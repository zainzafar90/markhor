import assert from "node:assert/strict";
import { test } from "node:test";

import { strToU8, zipSync } from "fflate";

import { extractOffice } from "./office-extract.ts";
import { officeKind } from "./office-kind.ts";
import { decodeEntities, elements } from "./office-xml.ts";
import { OFFICE_LIMITS, OfficeError, safeEntryName, unzipWanted } from "./office-zip.ts";

function zip(entries: Record<string, string>): Uint8Array {
  return zipSync(Object.fromEntries(Object.entries(entries).map(([k, v]) => [k, strToU8(v)])));
}

const DOCX = zip({
  "word/document.xml":
    '<w:document><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Plan &amp; scope</w:t></w:r></w:p>' +
    '<w:p><w:r><w:t xml:space="preserve">One </w:t></w:r><w:r><w:tab/><w:t>two</w:t></w:r></w:p>' +
    "<w:p/><w:p><w:r><w:t>&lt;script&gt;x&lt;/script&gt;</w:t></w:r></w:p></w:body></w:document>",
});

test("docx gives headings and paragraphs as plain text", () => {
  const out = extractOffice("docx", DOCX);

  assert.equal(out.kind, "docx");
  assert.deepEqual(out.kind === "docx" && out.paragraphs, [
    { heading: 1, text: "Plan & scope" },
    { heading: null, text: "One \ttwo" },
    { heading: null, text: "<script>x</script>" },
  ]);
});

const XLSX = zip({
  "xl/workbook.xml":
    '<workbook><sheets><sheet name="Data" sheetId="1" r:id="rId1"/><sheet name="Two" sheetId="2" r:id="rId2"/></sheets></workbook>',
  "xl/_rels/workbook.xml.rels":
    '<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="/xl/worksheets/sheet2.xml"/></Relationships>',
  "xl/sharedStrings.xml":
    "<sst><si><t>Name</t></si><si><r><t>Ann</t></r><r><t> B</t></r></si></sst>",
  "xl/worksheets/sheet1.xml":
    '<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="b"><v>1</v></c></row>' +
    '<row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2"><v>4.5</v></c><c r="D2" t="inlineStr"><is><t>hi</t></is></c></row></sheetData></worksheet>',
  "xl/worksheets/sheet2.xml":
    '<worksheet><sheetData><row><c r="A1"/><c r="B1"><v>7</v></c></row></sheetData></worksheet>',
});

test("xlsx gives each sheet as a table with shared strings", () => {
  const out = extractOffice("xlsx", XLSX);

  assert.equal(out.kind === "xlsx" && out.sheets.length, 2);
  assert.deepEqual(out.kind === "xlsx" && out.sheets[0]?.rows, [
    ["Name", "", "TRUE"],
    ["Ann B", "4.5", "", "hi"],
  ]);
  assert.deepEqual(out.kind === "xlsx" && out.sheets[1]?.rows, [["", "7"]]);
});

test("xlsx stops at the row and column caps", () => {
  const rows = Array.from({ length: 510 }, (_, i) => `<row><c r="A${i + 1}"><v>${i}</v></c></row>`);
  const wide = '<row><c r="AZ1"><v>1</v></c></row>';
  const bytes = zip({
    "xl/workbook.xml": '<sheets><sheet name="S" r:id="a"/></sheets>',
    "xl/_rels/workbook.xml.rels": '<Relationship Id="a" Target="worksheets/s.xml"/>',
    "xl/worksheets/s.xml": `<sheetData>${rows.join("")}${wide}</sheetData>`,
  });
  const out = extractOffice("xlsx", bytes);
  const sheet = out.kind === "xlsx" ? out.sheets[0] : undefined;

  assert.equal(sheet?.rows.length, 500);
  assert.equal(sheet?.moreRows, true);
  assert.equal(sheet?.moreColumns, false);

  const flagged = zip({
    "xl/workbook.xml": '<sheets><sheet name="S" r:id="a"/></sheets>',
    "xl/_rels/workbook.xml.rels": '<Relationship Id="a" Target="worksheets/s.xml"/>',
    "xl/worksheets/s.xml": `<sheetData>${wide}</sheetData>`,
  });
  const small = extractOffice("xlsx", flagged);

  assert.equal(small.kind === "xlsx" && small.sheets[0]?.moreColumns, true);
});

const slide = (text: string) =>
  `<p:sld><a:p><a:r><a:t>${text}</a:t></a:r></a:p><a:p></a:p></p:sld>`;

test("pptx gives slide text in numeric order", () => {
  const bytes = zip({
    "ppt/slides/slide10.xml": slide("Ten"),
    "ppt/slides/slide2.xml": slide("Two &amp; more"),
    "ppt/slides/slide1.xml": slide("One"),
    "ppt/notesSlides/notesSlide1.xml": slide("skip"),
  });
  const out = extractOffice("pptx", bytes);

  assert.deepEqual(out.kind === "pptx" && out.slides, [["One"], ["Two & more"], ["Ten"]]);
});

test("a missing part is a plain error", () => {
  assert.throws(() => extractOffice("docx", zip({ "other.xml": "x" })), OfficeError);
  assert.throws(() => extractOffice("docx", strToU8("not a zip at all")), OfficeError);
});

test("path tricks are refused", () => {
  for (const name of ["../a.xml", "a/../../b", "/etc/passwd", "a\\b", "C:/x", ""]) {
    assert.equal(safeEntryName(name), false, name);
  }

  assert.equal(safeEntryName("word/document.xml"), true);
  assert.throws(() => unzipWanted(zip({ "../evil": "x" }), () => false), /unsafe/);
});

test("size and unpacked caps are enforced", () => {
  const big = zip({ "word/document.xml": "a".repeat(5000) });

  assert.throws(
    () => unzipWanted(big, () => true, { ...OFFICE_LIMITS, entryBytes: 1000 }),
    /unpacks/,
  );
  assert.throws(
    () => unzipWanted(big, () => true, { ...OFFICE_LIMITS, unpackedBytes: 1000 }),
    /unpacks/,
  );
  assert.throws(() => unzipWanted(big, () => true, { ...OFFICE_LIMITS, fileBytes: 10 }), /larger/);
  assert.throws(() => unzipWanted(big, () => true, { ...OFFICE_LIMITS, entries: 0 }), /too many/);
});

test("kinds come from the extension", () => {
  assert.equal(officeKind("a/B.DOCX"), "docx");
  assert.equal(officeKind("x.xlsx"), "xlsx");
  assert.equal(officeKind("x.pptx"), "pptx");
  assert.equal(officeKind("x.doc"), null);
});

test("entities decode without producing markup", () => {
  assert.equal(decodeEntities("a &#65;&#x42; &amp;lt; &bogus; &#0;"), "a AB &lt; &bogus; ");
});

test("a zip bomb is refused before its output is produced", () => {
  const bomb = zipSync({ "word/document.xml": new Uint8Array(200 * 1024 * 1024) }, { level: 9 });
  const started = performance.now();

  assert.ok(bomb.length < OFFICE_LIMITS.fileBytes);
  assert.throws(() => unzipWanted(bomb, () => true), /more than the preview limit/);
  assert.ok(performance.now() - started < 1000);
});

test("a bomb with a forged small size stops at the real output limit", () => {
  const bomb = zipSync({ "word/document.xml": new Uint8Array(64 * 1024 * 1024) }, { level: 9 });
  const view = new DataView(bomb.buffer, bomb.byteOffset, bomb.byteLength);

  for (let at = 0; at + 28 < bomb.length; at += 1) {
    if (view.getUint32(at, true) === 0x02014b50) {
      view.setUint32(at + 24, 10, true);
    }
    if (view.getUint32(at, true) === 0x04034b50) {
      view.setUint32(at + 22, 10, true);
    }
  }

  assert.throws(() => unzipWanted(bomb, () => true), /more than the preview limit/);
});

test("unmatched opening tags scan in linear time", () => {
  const xml = "<w:p ".repeat(100_000) + '<w:p a="1">' + "<w:p>".repeat(100_000);
  const started = performance.now();

  assert.deepEqual(elements(xml, "w:p"), []);
  assert.ok(performance.now() - started < 500);
  assert.deepEqual(elements("<w:p><w:p/><w:pPr/>", "w:p"), [{ attrs: "", inner: "" }]);
});
