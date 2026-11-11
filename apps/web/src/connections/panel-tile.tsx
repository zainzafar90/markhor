import type { ReactElement, ReactNode } from "react";

import "./panel-row.css";

/* flat tile; dot is a status class from servers-section.css */
export function PanelTile(props: { children: ReactNode; dot?: ReactNode }): ReactElement {
  return (
    <span className="panel-tile">
      {props.children}
      {props.dot}
    </span>
  );
}
