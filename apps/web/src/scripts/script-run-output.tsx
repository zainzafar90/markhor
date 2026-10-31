import type { ReactElement, ReactNode } from "react";

import type { ScriptRun } from "../contract/workspace/project-script-contract.ts";
import { findLoopbackUrl } from "../preview/preview-address.ts";
import { runLabel, runTone } from "./script-status.ts";
import "../styles/scripts.css";

/* native details: folding and keyboard come free */
export function ScriptRunOutput(props: {
  run: ScriptRun;
  open: boolean;
  aside?: ReactNode;
  onOpenPreview?(url: string): void;
}): ReactElement {
  const { run } = props;
  const tone = runTone(run);
  const served = run.status === "running" ? findLoopbackUrl(run.output) : null;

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
        {served && props.onOpenPreview && (
          <button
            type="button"
            className="button small"
            onClick={() => props.onOpenPreview?.(`${served.port}${served.path}`)}
          >
            {`Open preview · ${served.port}`}
          </button>
        )}
        <pre className="script-run-output">{run.output === "" ? "No output yet." : run.output}</pre>
      </div>
    </details>
  );
}
