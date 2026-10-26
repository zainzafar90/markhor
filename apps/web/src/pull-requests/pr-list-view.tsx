import type { ReactElement } from "react";

import { PaneHeader } from "../shell/pane-header.tsx";

/* placeholder; the PR read lane replaces this body */
export function PrListView(props: {
  envKey: string;
  projectId: string;
  onOpenDrawer: (() => void) | null;
}): ReactElement {
  return (
    <>
      <PaneHeader title="Pull requests" onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body">
        <p className="view-note">The pull request list is not built yet.</p>
      </div>
    </>
  );
}
