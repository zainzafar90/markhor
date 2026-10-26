import type { ReactElement, ReactNode } from "react";

/* uncontrolled: find opens it by setting open on the element */
export function DetailsView(props: { summary: ReactNode; children: ReactNode }): ReactElement {
  return (
    <details className="md-details">
      <summary className="md-details-summary">{props.summary}</summary>
      <div className="md-details-body">{props.children}</div>
    </details>
  );
}
