import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { agentsQuery } from "../../agents/agents-queries.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { Harness } from "../../contract/agent/harness-contract.ts";
import { askToLeave } from "../../file-editor/file-editor-leave.ts";
import { settingsView, useMainView } from "../../shell/use-main-view.ts";
import { agentPreflight } from "./agent-preflight-model.ts";

/* enabled false: reads cache, never probes the CLIs */
export function AgentPreflightNotice(props: { harness: Harness | null }): ReactElement | null {
  const session = useAppSession();
  const [, showView] = useMainView();
  const { data } = useQuery({ ...agentsQuery(session), enabled: false });
  const notice = agentPreflight(data, props.harness);

  if (notice === null) {
    return null;
  }

  return (
    <p role="status" className="composer-notice composer-preflight">
      <span>{notice.fix === null ? notice.text : `${notice.text} ${notice.fix}`}</span>
      <button
        type="button"
        className="link-button"
        onClick={() =>
          void askToLeave().then(
            (leave) =>
              leave && showView(settingsView("agents", { envKey: session.environment.key })),
          )
        }
      >
        Open agent settings
      </button>
    </p>
  );
}
