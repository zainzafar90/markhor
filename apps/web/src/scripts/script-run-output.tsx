import type { ReactElement, ReactNode } from "react";

import type { ScriptRun } from "../contract/project-script-contract.ts";
import { runLabel, runTone } from "./script-status.ts";
import "../styles/scripts.css";

/* native details: folding and keyboard come free */
export function ScriptRunOutput(props: {
  run: ScriptRun;
  open: boolean;
  aside?: ReactNode;
}): ReactElement {
  const { run } = props;
  const tone = runTone(run);

  return (
    <details className={`script-run script-run-${tone}`} open={props.open}>
      <summary className="script-run-head">
        <span className="script-run-dot" aria-hidden="true" />
        <span className="script-run-label" role={tone === "bad" ? "alert" : undefined}>
          {runLabel(run)}
        </span>
        {props.aside}
      </summary>
      <div className="script-run-body">
        <code className="script-run-command">$ {run.command}</code>
        {run.output_truncated && <p className="panel-muted">Earlier output was cut.</p>}
        <pre className="script-run-output">{run.output === "" ? "No output yet." : run.output}</pre>
      </div>
    </details>
  );
}
