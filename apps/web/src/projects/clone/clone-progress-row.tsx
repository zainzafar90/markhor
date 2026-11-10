import type { ReactElement } from "react";

import { useCloneProgressLabel } from "./clone-progress.ts";

export function CloneProgressRow(props: { projectId: string; busy: boolean }): ReactElement {
  const label = useCloneProgressLabel(props.projectId);

  return (
    <p className="form-hint clone-progress" role="status" aria-live="polite">
      {props.busy ? label : ""}
    </p>
  );
}
