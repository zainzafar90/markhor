import type { ReactElement, ReactNode } from "react";

import { CloseIcon } from "../../art/icon.tsx";
import "../../styles/step-row.css";

/* one row shape for every step */
export function StepRow(props: {
  icon: ReactNode;
  open: boolean;
  onToggle(): void;
  failed?: boolean;
  live?: boolean;
  trailing?: ReactNode;
  children: ReactNode;
}): ReactElement {
  return (
    <button type="button" className="step-row" aria-expanded={props.open} onClick={props.onToggle}>
      <span className="step-icon">{props.icon}</span>
      <span className="step-text" data-live={props.live || undefined}>
        {props.children}
      </span>
      {props.failed === true && (
        <span className="tool-fail" role="img" aria-label="Failed">
          <CloseIcon size={12} />
        </span>
      )}
      <span className="tool-chevron" aria-hidden="true" />
      {props.trailing}
    </button>
  );
}
