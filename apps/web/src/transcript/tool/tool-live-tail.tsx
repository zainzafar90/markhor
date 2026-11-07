import type { ReactElement } from "react";

import { withoutSecrets } from "../../errors/error-secrets.ts";
import { shownLines, useLiveTail } from "./live-output.ts";

/* running command output, until result */
export function ToolLiveTail(props: {
  runId: string | null;
  toolId: string | null;
}): ReactElement | null {
  const tail = useLiveTail(props.runId, props.toolId);

  if (tail === undefined || tail.trim() === "") {
    return null;
  }

  return (
    <pre className="tool-live" aria-live="off">
      {withoutSecrets(shownLines(tail))}
    </pre>
  );
}
