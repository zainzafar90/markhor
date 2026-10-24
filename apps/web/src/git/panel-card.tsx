import type { ReactElement, ReactNode } from "react";

/* native details: keyboard and folding come free */
export function PanelCard(props: {
  title: string;
  aside?: ReactNode;
  children: ReactNode;
}): ReactElement {
  return (
    <details className="panel-card" open>
      <summary className="panel-card-head">
        <span>{props.title}</span>
        {props.aside && <span className="panel-card-aside">{props.aside}</span>}
      </summary>
      <div className="panel-card-body">{props.children}</div>
    </details>
  );
}
