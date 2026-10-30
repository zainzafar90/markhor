import type { ReactElement, ReactNode } from "react";

type Label = { label: string; note?: string | null };

function RowText(props: Label): ReactElement {
  return (
    <span className="setup-text">
      <span className="setup-label">{props.label}</span>
      {props.note ? <span className="setup-note">{props.note}</span> : null}
    </span>
  );
}

/* label left, value right; no card, no fill */
export function SetupRow(props: Label & { children: ReactNode }): ReactElement {
  return (
    <li className="setup-item">
      <div className="setup-row">
        <RowText label={props.label} note={props.note} />
        <span className="setup-value">{props.children}</span>
      </div>
    </li>
  );
}

function Chevron(): ReactElement {
  return (
    <svg className="setup-chevron" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
      <path d="M3 4.5 6 7.5 9 4.5" fill="none" stroke="currentColor" strokeWidth="1.4" />
    </svg>
  );
}

export type ExpandRowProps = Label & {
  id: string;
  summary: ReactNode;
  open: boolean;
  onToggle(): void;
  children: ReactNode;
};

/* the row is the button; its panel opens in place */
export function ExpandRow(props: ExpandRowProps): ReactElement {
  return (
    <li className="setup-item" data-open={props.open}>
      <button
        type="button"
        className="setup-row setup-row-button"
        aria-expanded={props.open}
        aria-controls={props.id}
        onClick={props.onToggle}
      >
        <RowText label={props.label} note={props.note} />
        <span className="setup-value">
          {props.summary}
          <Chevron />
        </span>
      </button>
      {props.open && (
        <div id={props.id} className="setup-panel">
          {props.children}
        </div>
      )}
    </li>
  );
}
