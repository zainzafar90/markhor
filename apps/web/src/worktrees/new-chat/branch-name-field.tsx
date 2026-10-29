import { useId, type ReactElement } from "react";

import { sanitizeBranchName, typedBranch } from "./branch-name.ts";

function previewText(value: string, prefix: string): string {
  const typed = typedBranch(value, prefix);

  if (typed === null) {
    return `Named ${prefix}… from the chat's title.`;
  }

  return typed === value ? "Created with this name." : `Created as ${typed}`;
}

/* starts at the prefix; typing past it names the branch */
export function BranchNameField(props: {
  prefix: string;
  value: string;
  onChange(value: string): void;
}): ReactElement {
  const id = useId();
  const clean = sanitizeBranchName(props.value);

  return (
    <div className="form-field">
      <label htmlFor={id}>Branch name</label>
      <input
        id={id}
        className="mono"
        value={props.value}
        spellCheck={false}
        autoComplete="off"
        autoCapitalize="none"
        aria-describedby={`${id}-hint`}
        aria-invalid={props.value !== "" && clean === ""}
        onChange={(event) => props.onChange(event.target.value)}
      />
      <p id={`${id}-hint`} className="form-hint">
        {previewText(props.value, props.prefix)}
      </p>
    </div>
  );
}
