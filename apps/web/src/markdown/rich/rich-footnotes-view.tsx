import { useContext, useId, type ReactElement, type ReactNode } from "react";

import { unstickBeforeJump } from "../../transcript/stream/transcript-jump-intent.ts";
import { footnoteLink, MarkdownFootnoteContext } from "./rich-footnote-link.ts";

type FootnoteRow = { number: number; id: string; body: ReactNode };

function jump(from: Element, number: number, target: "note" | "ref"): void {
  const root = from.closest(".markdown");
  const found = root?.querySelector(`[data-footnote-${target}="${number}"]`);

  unstickBeforeJump(found);
  found?.scrollIntoView({ block: "center" });

  if (found?.id) {
    window.location.hash = encodeURIComponent(found.id);
  }
}

export function FootnoteRef(props: { number: number }): ReactElement {
  const link = footnoteLink(useContext(MarkdownFootnoteContext), props.number);
  const id = useId();

  return (
    <sup className="md-footnote-ref" data-footnote-ref={props.number} id={id}>
      <a
        href={link.href}
        className="md-footnote-link"
        aria-label={`Footnote ${props.number}`}
        onClick={(event) => jump(event.currentTarget, props.number, "note")}
      >
        {props.number}
      </a>
    </sup>
  );
}

export function FootnotesView(props: { rows: readonly FootnoteRow[] }): ReactElement {
  const scope = useContext(MarkdownFootnoteContext);

  return (
    <section className="md-footnotes" aria-label="Footnotes">
      <ol className="md-footnote-list">
        {props.rows.map((row) => (
          <li
            key={row.id}
            className="md-footnote"
            data-footnote-note={row.number}
            id={footnoteLink(scope, row.number).id}
          >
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
