import { useId, type ReactElement, type ReactNode } from "react";

import "./settings-row.css";
import "./settings-controls.css";

/* a titled run of rows; one hairline between them */
export function SettingsGroup(props: {
  title?: string;
  note?: string;
  children: ReactNode;
}): ReactElement {
  const titleId = useId();

  return (
    <section className="settings-group" aria-labelledby={props.title ? titleId : undefined}>
      {props.title && (
        <h3 id={props.title ? titleId : undefined} className="settings-group-title">
          {props.title}
        </h3>
      )}
      {props.note && <p className="settings-note">{props.note}</p>}
      <div className="settings-rows">{props.children}</div>
    </section>
  );
}

/* title and one-line note left, the control right */
export function SettingsRow(props: {
  title: string;
  note?: ReactNode;
  /* ties the title to a field inside the control */
  htmlFor?: string;
  stacked?: boolean;
  children?: ReactNode;
}): ReactElement {
  const noteId = useId();

  return (
    <div
      className="settings-row"
      data-stacked={props.stacked ? "true" : undefined}
      aria-describedby={props.note ? noteId : undefined}
    >
      <div className="settings-row-text">
        {props.htmlFor ? (
          <label className="settings-row-title" htmlFor={props.htmlFor}>
            {props.title}
          </label>
        ) : (
          <span className="settings-row-title">{props.title}</span>
        )}
        {props.note && (
          <p id={noteId} className="settings-row-note">
            {props.note}
          </p>
        )}
      </div>
      {props.children && <div className="settings-row-control">{props.children}</div>}
    </div>
  );
}

export function SettingsProblem(props: { children: ReactNode }): ReactElement {
  return (
    <p className="settings-problem" role="alert">
      {props.children}
    </p>
  );
}
