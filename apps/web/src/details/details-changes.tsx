import type { ReactElement } from "react";

import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import type { DiffLoad } from "../git/use-diff.ts";
import { splitPath, topChanges } from "./details-model.ts";
import { DetailsSection } from "./details-section.tsx";

function Note(props: { text: string }): ReactElement {
  return (
    <DetailsSection title="Changes">
      <p className="details-faint" role="status">
        {props.text}
      </p>
    </DetailsSection>
  );
}

export function DetailsChanges(props: {
  load: DiffLoad | undefined;
  loading: boolean;
  envLabel: string;
  onOpenDiff(): void;
}): ReactElement {
  const { load } = props;

  if (load === undefined) {
    return <Note text={props.loading ? "Reading git…" : "No git folder for this chat."} />;
  }

  if (load.kind === "failed") {
    return <Note text={workspaceErrorCopy(load.result, { envLabel: props.envLabel })} />;
  }

  const { diff } = load;
  const { shown, more } = topChanges(diff.files);

  if (shown.length === 0) {
    return <Note text={`No changes against ${diff.base_branch} yet.`} />;
  }

  return (
    <DetailsSection title="Changes">
      <ul className="details-list">
        {shown.map((file) => {
          const { dir, name } = splitPath(file.path);

          return (
            <li key={file.path} className="details-row">
              <span className="details-row-text details-file" title={file.path}>
                <span className="details-faint">{dir}</span>
                {name}
              </span>
              <span className="diff-counts tabular">
                <span className="diff-add">+{file.additions ?? 0}</span>
                <span className="diff-del">−{file.deletions ?? 0}</span>
              </span>
            </li>
          );
        })}
      </ul>
      <button type="button" className="details-link" onClick={props.onOpenDiff}>
        {more > 0 ? `+${more} more · View diff` : "View diff"}
      </button>
    </DetailsSection>
  );
}
