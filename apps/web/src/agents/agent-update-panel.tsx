import type { ReactElement } from "react";

import type { AgentUpdateView } from "../contract/agent-cli-contract.ts";
import { updateLine } from "./agent-card-model.ts";

/* the last 32 KiB of the updater's own words, newest at the bottom */
export function AgentUpdatePanel(props: { update: AgentUpdateView }): ReactElement {
  const { update } = props;
  const failed = update.outcome === "failed";

  return (
    <div className="agents-update" data-outcome={update.outcome}>
      <p
        className={failed ? "agents-update-line agents-update-failed" : "agents-update-line"}
        role={failed ? "alert" : "status"}
      >
        {updateLine(update)}
      </p>
      {update.output !== "" && (
        <pre
          ref={(element) => {
            if (element !== null) {
              element.scrollTop = element.scrollHeight;
            }
          }}
          className="agents-log"
          tabIndex={0}
          aria-label="Updater output"
        >
          {update.output}
        </pre>
      )}
    </div>
  );
}
