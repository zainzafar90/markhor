import type { ReactElement } from "react";

import type { SubagentFacts } from "../../contract/subagent/subagent-facts-contract.ts";
import { ModalDialog } from "../../shell/modal-dialog.tsx";
import { SubagentMark } from "./subagent-mark.tsx";
import { subagentHeadline } from "./subagent-headline.ts";
import { SubagentStopButton } from "./subagent-stop-button.tsx";

export function SubagentDialog(props: {
  facts: SubagentFacts;
  runId: string | null;
  conversationId?: string;
  onClose(): void;
}): ReactElement {
  const { facts } = props;
  const stoppable = facts.status === "running" && facts.can_stop === true;

  return (
    <ModalDialog title="Sub-agent work" onClose={props.onClose} wide>
      <p className="modal-text subagent-dialog-head">
        <SubagentMark conversationId={props.conversationId} />
        {subagentHeadline(facts)}
      </p>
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
        {stoppable && facts.task_id !== undefined && props.runId !== null && (
          <SubagentStopButton runId={props.runId} taskId={facts.task_id} />
        )}
        <button type="button" className="button" autoFocus onClick={props.onClose}>
          Close
        </button>
      </div>
    </ModalDialog>
  );
}
