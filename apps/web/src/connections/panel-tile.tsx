import type { ReactElement, ReactNode } from "react";

import "./panel-row.css";

/* flat tile with status dot */
export function PanelTile(props: { children: ReactNode; dot?: ReactNode }): ReactElement {
  return (
    <span className="panel-tile">
      {props.children}
      {props.dot}
    </span>
  );
}
