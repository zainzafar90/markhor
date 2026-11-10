import type { ReactElement } from "react";

import type { OfficeText } from "./office-extract.ts";
import { SHEET_LIMITS, type SheetTable } from "./office-xlsx.ts";
import "../file-preview.css";

function Note(props: { text: string }): ReactElement {
  return <p className="panel-muted file-viewer-note">{props.text}</p>;
}

function SheetView(props: { sheet: SheetTable }): ReactElement {
  const { sheet } = props;
  const note = [
    sheet.moreRows ? `first ${SHEET_LIMITS.maxRows} rows` : null,
    sheet.moreColumns ? `first ${SHEET_LIMITS.maxColumns} columns` : null,
  ].filter((part) => part !== null);

  return (
    <section>
      <h3 className="file-office-heading">{sheet.name}</h3>
      {note.length > 0 && <Note text={`Showing the ${note.join(" and ")}.`} />}
      <div
        className="file-preview-scroll"
        role="region"
        aria-label={`Sheet ${sheet.name}`}
        tabIndex={0}
      >
        <table className="file-csv">
          <tbody>
            {sheet.rows.map((row, index) => (
              <tr key={index}>
                {row.map((cell, column) => (
                  <td key={column} title={cell.slice(0, 500)}>
                    {cell.slice(0, 500)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

export function OfficeBody(props: { text: OfficeText }): ReactElement {
  const { text } = props;

  if (text.kind === "docx") {
    return (
      <div className="file-office-doc" tabIndex={0} role="region" aria-label="Document text">
        {text.paragraphs.length === 0 && <Note text="This document has no text." />}
        {text.paragraphs.map((paragraph, index) =>
          paragraph.heading === null ? (
            <p key={index}>{paragraph.text}</p>
          ) : (
            <p key={index} className="file-office-heading">
              {paragraph.text}
            </p>
          ),
        )}
        {text.more && <Note text="Showing the first part of this document." />}
      </div>
    );
  }

  if (text.kind === "xlsx") {
    return (
      <>
        {text.sheets.length === 0 && <Note text="This workbook has no sheets." />}
        {text.sheets.map((sheet) => (
          <SheetView key={sheet.name} sheet={sheet} />
        ))}
        {text.moreSheets && <Note text={`Showing the first ${SHEET_LIMITS.maxSheets} sheets.`} />}
      </>
    );
  }

  return (
    <div className="file-office-doc" tabIndex={0} role="region" aria-label="Slide text">
      {text.slides.length === 0 && <Note text="This deck has no slides." />}
      {text.slides.map((lines, index) => (
        <section key={index}>
          <h3 className="file-office-heading">{`Slide ${index + 1}`}</h3>
          {lines.map((line, at) => (
            <p key={at}>{line}</p>
          ))}
        </section>
      ))}
      {text.more && <Note text="Showing the first slides only." />}
    </div>
  );
}
