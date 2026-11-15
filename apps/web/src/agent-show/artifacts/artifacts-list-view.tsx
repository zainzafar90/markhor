import type { ReactElement } from "react";

import { ArtifactChangedRow } from "./artifact-changed-row.tsx";
import { ArtifactRow } from "./artifact-row.tsx";
import type { ArtifactList, ChangedArtifact, ShownArtifact } from "./artifacts-changed-list.ts";
import { moreChangedText } from "./artifacts-text.ts";
import "./artifacts.css";

export type ArtifactActions = {
  onOpen(entry: ShownArtifact): void;
  onJump(entry: ShownArtifact): void;
  onOpenChanged(entry: ChangedArtifact): void;
  onJumpChanged(entry: ChangedArtifact): void;
};

export function ArtifactsListView(props: {
  list: ArtifactList;
  actions: ArtifactActions;
}): ReactElement {
  const { list, actions } = props;
  const headed = list.changed.length > 0;

  return (
    <div className="artifact-groups" aria-label="Artifacts">
      {list.shown.length > 0 && (
        <section>
          {headed && <h3 className="artifact-heading">Shown</h3>}
          <ul className="artifact-list">
            {list.shown.map((entry) => (
              <ArtifactRow
                key={entry.path}
                entry={entry}
                onOpen={actions.onOpen}
                onJump={actions.onJump}
              />
            ))}
          </ul>
        </section>
      )}
      {headed && (
        <section>
          <h3 className="artifact-heading">Changed</h3>
          <ul className="artifact-list">
            {list.changed.map((entry) => (
              <ArtifactChangedRow
                key={entry.path}
                entry={entry}
                onOpen={actions.onOpenChanged}
                onJump={actions.onJumpChanged}
              />
            ))}
          </ul>
          {list.more > 0 && <p className="artifact-more">{moreChangedText(list.more)}</p>}
        </section>
      )}
    </div>
  );
}
