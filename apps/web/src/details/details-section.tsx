import type { ReactElement, ReactNode } from "react";

import "./details.css";

export function DetailsSection(props: {
  title: string;
  aside?: ReactNode;
  children: ReactNode;
}): ReactElement {
  return (
    <section className="details-section">
      <h3 className="details-label">
        <span>{props.title}</span>
        {props.aside !== undefined && <span className="details-aside">{props.aside}</span>}
      </h3>
      {props.children}
    </section>
  );
}
