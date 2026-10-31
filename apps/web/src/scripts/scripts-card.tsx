import { useQuery } from "@tanstack/react-query";
import type { ReactElement } from "react";

import { useAppSession } from "../app/app-context.tsx";
import type { ProjectScript, ScriptRun } from "../contract/workspace/project-script-contract.ts";
import { PanelCard } from "../git/panel-card.tsx";
import { projectScriptsQuery, scriptRunsQuery } from "./script-queries.ts";
import { ScriptRunOutput } from "./script-run-output.tsx";
import { scriptRows } from "./script-rows.ts";
import { useLaunchError, useScriptLauncher, useScriptStopper } from "./use-script-launcher.ts";

function ScriptRow(props: {
  script: ProjectScript | null;
  run: ScriptRun | undefined;
  onRun(): void;
  onStop(runId: string): void;
  onOpenPreview(url: string): void;
}): ReactElement {
  const { script, run } = props;
  const running = run?.status === "running";

  return (
    <li className="script-row">
      <div className="script-row-head">
        <span className="script-row-name">{script?.name ?? run?.name}</span>
        <code className="script-row-command" title={run?.command ?? script?.command}>
          {run?.command ?? script?.command}
        </code>
        {running && run ? (
          <button type="button" className="button" onClick={() => props.onStop(run.run_id)}>
            Stop
          </button>
        ) : (
          <button type="button" className="button" onClick={props.onRun}>
            Run
          </button>
        )}
      </div>
      {run && (
        <ScriptRunOutput
          run={run}
          open={running || run.status === "failed"}
          onOpenPreview={props.onOpenPreview}
        />
      )}
    </li>
  );
}

/* the project's scripts, run in this chat's folder */
export function ScriptsCard(props: {
  conversationId: string;
  projectId: string;
  onOpenPreview(url: string): void;
}): ReactElement {
  const session = useAppSession();
  const scripts = useQuery(projectScriptsQuery(session, props.projectId));
  const runs = useQuery(scriptRunsQuery(session, props.conversationId));
  const launch = useScriptLauncher();
  const stop = useScriptStopper();
  const problem = useLaunchError(props.conversationId);
  const list = scriptRows(scripts.data ?? [], runs.data ?? []);

  return (
    <PanelCard title="Scripts">
      {scripts.isPending && <p className="panel-muted">Loading scripts…</p>}
      {scripts.error && (
        <p className="message-error">Scripts unavailable: {scripts.error.message}</p>
      )}
      {scripts.isSuccess && list.length === 0 && (
        <p className="panel-muted">No scripts yet. Add them in the project's settings.</p>
      )}
      {problem && (
        <p role="alert" className="message-error">
          {problem}
        </p>
      )}
      {list.length > 0 && (
        <ul className="script-rows">
          {list.map(({ script, run }) => (
            <ScriptRow
              key={script?.name ?? run?.run_id}
              script={script}
              run={run}
              onRun={() => {
                if (script) {
                  launch(props.conversationId, script.name);
                }
              }}
              onStop={(runId) => stop(props.conversationId, runId)}
              onOpenPreview={props.onOpenPreview}
            />
          ))}
        </ul>
      )}
    </PanelCard>
  );
}
