import type { ReactElement } from "react";

import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { subagentHeadline } from "./subagent-headline.ts";

export function SubagentDialog(props: { facts: SubagentFacts; onClose(): void }): ReactElement {
  const { facts } = props;

  return (
    <ModalDialog title="Sub-agent work" onClose={props.onClose} wide>
      <p className="modal-text">{subagentHeadline(facts)}</p>
      {facts.summary !== undefined && <p className="modal-text">{facts.summary}</p>}
      {facts.steps.length === 0 ? (
        <p className="modal-text">No steps recorded yet.</p>
      ) : (
        <ol className="subagent-dialog-steps">
          {facts.steps.map((step, index) => (
            <li key={`${index}-${step}`}>{step}</li>
          ))}
        </ol>
      )}
      <div className="modal-actions">
        <button type="button" className="button" autoFocus onClick={props.onClose}>
          Close
        </button>
      </div>
    </ModalDialog>
  );
}
