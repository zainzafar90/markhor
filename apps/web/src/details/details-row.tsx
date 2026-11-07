import type { ReactElement, ReactNode } from "react";

import "./details.css";

/* icon, label, muted detail, then the action */
export function DetailsRow(props: {
  icon: ReactNode;
  label: ReactNode;
  detail?: ReactNode;
  action?: ReactNode;
  onPress?(): void;
  /* long details lose their start, not their end */
  clipStart?: boolean;
  status?: string;
}): ReactElement {
  const text = (
    <>
      <span className="details-row-label">{props.label}</span>
      {props.detail !== undefined && (
        <span className="details-row-detail" data-clip={props.clipStart ? "start" : undefined}>
          <bdi>{props.detail}</bdi>
        </span>
      )}
    </>
  );

  return (
    <div className="details-row" data-status={props.status}>
      <span className="details-row-icon">{props.icon}</span>
      {props.onPress ? (
        <button type="button" className="details-row-main" onClick={props.onPress}>
          {text}
        </button>
      ) : (
        <span className="details-row-main">{text}</span>
      )}
      {props.action}
    </div>
  );
}
