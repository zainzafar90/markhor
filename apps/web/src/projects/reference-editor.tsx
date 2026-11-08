import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import type { ReferenceDir } from "../contract/workspace/project-contract.ts";
import { FolderBrowser } from "./folder-browser.tsx";
import { hintProblem, MAX_HINT_CHARS, MAX_REFERENCES } from "./project-rules.ts";

/* agents read these but never write them */
export function ReferenceEditor(props: {
  session: AppSession;
  projectPath: string;
  references: readonly ReferenceDir[];
  onChange(references: ReferenceDir[]): void;
}): ReactElement {
  const [browsing, setBrowsing] = useState(false);
  const { references } = props;
  const full = references.length >= MAX_REFERENCES;

  function update(index: number, hint: string): void {
    props.onChange(
      references.map((each, at) =>
        at === index ? { ...each, hint: hint === "" ? null : hint } : each,
      ),
    );
  }

  return (
    <fieldset className="reference-editor">
      <legend>Reference folders</legend>
      <p className="form-hint">
        Agents can't edit these, but shell commands could still copy over them. A one-line hint
        sends them straight to the right place.
      </p>
      {references.length === 0 && <p className="form-hint">None yet.</p>}
      <ul className="reference-list">
        {references.map((reference, index) => {
          const problem = reference.hint === null ? null : hintProblem(reference.hint);

          return (
            <li key={reference.path} className="reference-item">
              <span className="panel-path">{reference.path}</span>
              <input
                aria-label={`Hint for ${reference.path}`}
                value={reference.hint ?? ""}
                maxLength={MAX_HINT_CHARS}
                placeholder="e.g. card patterns are in src/components/cards"
                onChange={(event) => update(index, event.target.value)}
              />
              <button
                type="button"
                className="button small quiet"
                onClick={() => props.onChange(references.filter((_, at) => at !== index))}
              >
                Remove
              </button>
              {problem && <p className="form-error">{problem}</p>}
            </li>
          );
        })}
      </ul>
      {browsing ? (
        <FolderBrowser
          session={props.session}
          chooseLabel="Add this folder"
          onChoose={(path) => {
            setBrowsing(false);

            if (path !== props.projectPath && !references.some((each) => each.path === path)) {
              props.onChange([...references, { path, hint: null }]);
            }
          }}
        />
      ) : (
        <button
          type="button"
          className="button small"
          disabled={full}
          onClick={() => setBrowsing(true)}
        >
          {full ? `At most ${MAX_REFERENCES} folders` : "Add reference folder"}
        </button>
      )}
    </fieldset>
  );
}
