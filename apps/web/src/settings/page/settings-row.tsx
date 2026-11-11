import { useId, useRef, type ReactElement, type ReactNode } from "react";

import { ROW_ID_PREFIX, useRowAim } from "../registry/settings-row-aim.ts";
import { rowAnchor } from "../registry/settings-row-spec.ts";

import "./settings-row.css";
import "./settings-controls.css";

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
      <div className="settings-rows panel-group">{props.children}</div>
    </section>
  );
}

/* title and one-line note left, the control right */
export function SettingsRow(props: {
  title: string;
  note?: ReactNode;
  /* ties title to a field inside the control */
  htmlFor?: string;
  stacked?: boolean;
  children?: ReactNode;
}): ReactElement {
  const noteId = useId();
  const row = useRef<HTMLDivElement>(null);
  const anchor = rowAnchor(props.title);

  useRowAim(anchor, row);

  return (
    <div
      ref={row}
      id={`${ROW_ID_PREFIX}${anchor}`}
      className="settings-row"
      onAnimationEnd={(event) => event.currentTarget.removeAttribute("data-aimed")}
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

/* search target for rowless controls */
export function SettingsAnchor(props: { title: string; children: ReactNode }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const anchor = rowAnchor(props.title);

  useRowAim(anchor, box);

  return (
    <div ref={box} id={`${ROW_ID_PREFIX}${anchor}`}>
      {props.children}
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
