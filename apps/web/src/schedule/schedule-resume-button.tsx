import type { ReactElement } from "react";

import { useScheduleResume } from "./use-schedule-resume.ts";
import "../styles/schedule-inline.css";

export function ScheduleResumeButton(props: {
  conversationId: string;
  runId: string;
}): ReactElement | null {
  const { view, resume, cancel } = useScheduleResume(props.conversationId, props.runId);

  if (view.kind === "hidden") {
    return null;
  }

  return (
    <div className="schedule-resume">
      {view.kind === "offer" ? (
        <button type="button" className="button small" disabled={view.pending} onClick={resume}>
          {view.pending ? "Scheduling…" : view.label}
        </button>
      ) : (
        <>
          <span className="schedule-resume-text" role="status">
            {view.label}
          </span>
          <button
            type="button"
            className="button small quiet"
            disabled={view.pending}
            onClick={cancel}
          >
            {view.pending ? "Cancelling…" : "Cancel"}
          </button>
        </>
      )}
      {view.error !== null && (
        <span className="message-error" role="alert">
          {view.error}
        </span>
      )}
    </div>
  );
}
