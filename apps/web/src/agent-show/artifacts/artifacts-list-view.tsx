import type { ReactElement } from "react";

import { ArtifactRow } from "./artifact-row.tsx";
import type { Artifact } from "./artifacts-list.ts";
import "./artifacts.css";

export function ArtifactsListView(props: {
  entries: readonly Artifact[];
  onOpen(entry: Artifact): void;
  onJump(entry: Artifact): void;
}): ReactElement {
  return (
    <ul className="artifact-list" aria-label="Artifacts">
      {props.entries.map((entry) => (
        <ArtifactRow key={entry.path} entry={entry} onOpen={props.onOpen} onJump={props.onJump} />
      ))}
    </ul>
  );
}
