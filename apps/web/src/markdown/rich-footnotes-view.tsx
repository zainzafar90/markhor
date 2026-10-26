import type { ReactElement, ReactNode } from "react";

export type FootnoteRow = { number: number; id: string; body: ReactNode };

/* the note sits in the same reply, so jumping never leaves it */
function jump(from: Element, number: number, target: "note" | "ref"): void {
  const root = from.closest(".markdown");
  const found = root?.querySelector(`[data-footnote-${target}="${number}"]`);

  found?.scrollIntoView({ block: "center" });
}

export function FootnoteRef(props: { number: number }): ReactElement {
  return (
    <sup className="md-footnote-ref" data-footnote-ref={props.number}>
      <button
        type="button"
        className="md-footnote-link"
        aria-label={`Footnote ${props.number}`}
        onClick={(event) => jump(event.currentTarget, props.number, "note")}
      >
        {props.number}
      </button>
    </sup>
  );
}

export function FootnotesView(props: { rows: readonly FootnoteRow[] }): ReactElement {
  return (
    <section className="md-footnotes" aria-label="Footnotes">
      <ol className="md-footnote-list">
        {props.rows.map((row) => (
          <li key={row.id} className="md-footnote" data-footnote-note={row.number}>
            {row.body}
            <button
              type="button"
              className="md-footnote-back"
              aria-label={`Back to reference ${row.number}`}
              onClick={(event) => jump(event.currentTarget, row.number, "ref")}
            >
              ↩
            </button>
          </li>
        ))}
      </ol>
    </section>
  );
}
