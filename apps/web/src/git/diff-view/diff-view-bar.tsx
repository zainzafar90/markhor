import type { ReactElement } from "react";

import { DiffFindBar } from "./find/diff-find-bar.tsx";
import { DiffViewMenu } from "./diff-view-menu.tsx";

export type ViewedCount = { viewed: number; total: number };

/* shared by every diff list; per-device choices */
export function DiffViewBar(props: { hasTests: boolean; rendered: object }): ReactElement {
  return (
    <DiffFindBar rendered={props.rendered}>
      <DiffViewMenu hasTests={props.hasTests} />
    </DiffFindBar>
  );
}
