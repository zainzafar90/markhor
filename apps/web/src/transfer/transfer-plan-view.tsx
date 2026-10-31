import type { ReactElement } from "react";

import type { TransferPreview } from "../contract/transfer/transfer-preview-contract.ts";
import {
  agentLine,
  branchLine,
  folderLine,
  movesLines,
  staysLines,
  withMachineLabels,
} from "./transfer-plan-text.ts";

function Column(props: { title: string; lines: readonly string[] }): ReactElement {
  return (
    <section className="transfer-column" aria-label={props.title}>
      <h3 className="transfer-column-title">{props.title}</h3>
      <ul className="transfer-lines">
        {props.lines.map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
    </section>
  );
}

/* the dry run: two columns, then where it lands and who runs it */
export function TransferPlanView(props: {
  preview: TransferPreview;
  sourceLabel: string;
  targetLabel: string;
}): ReactElement {
  const preview = withMachineLabels(props.preview, props.sourceLabel, props.targetLabel);
  const folder = folderLine(preview);
  const branch = branchLine(preview);

  return (
    <div className="transfer-plan">
      <div className="transfer-columns">
        <Column title="Moves" lines={movesLines(preview)} />
        <Column title={`Stays on ${preview.source_name}`} lines={staysLines(preview)} />
      </div>
      <dl className="transfer-facts">
        <dt>Folder</dt>
        <dd>{folder.text}</dd>
        {branch !== null && (
          <>
            <dt>Branch</dt>
            <dd>{branch}</dd>
          </>
        )}
        <dt>Agent</dt>
        <dd>{agentLine(preview)}</dd>
      </dl>
    </div>
  );
}
