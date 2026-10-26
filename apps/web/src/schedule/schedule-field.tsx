import type { ReactElement, ReactNode } from "react";

import type { ScheduleForm } from "./schedule-form.ts";
import type { FormErrors } from "./schedule-form-parse.ts";

export type FieldProps = {
  form: ScheduleForm;
  errors: FormErrors;
  onChange(patch: Partial<ScheduleForm>): void;
};

type InvalidProps = { "aria-invalid"?: true; "aria-describedby"?: string };

/* ties a control to its error text */
export function invalidProps(error: string | undefined, id: string): InvalidProps {
  return error ? { "aria-invalid": true, "aria-describedby": `${id}-error` } : {};
}

export function ScheduleField(props: {
  id: string;
  label: string;
  error?: string;
  hint?: string;
  children: ReactNode;
}): ReactElement {
  return (
    <div className="form-field">
      <label htmlFor={props.id}>{props.label}</label>
      {props.children}
      {props.hint && <p className="form-hint">{props.hint}</p>}
      {props.error && (
        <p className="form-error" role="alert" id={`${props.id}-error`}>
          {props.error}
        </p>
      )}
    </div>
  );
}
