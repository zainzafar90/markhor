import { useState, type ReactElement } from "react";

import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";

type ResumeState = { kind: "idle" } | { kind: "resuming" } | { kind: "failed"; message: string };

const REASON_TEXT: Record<string, string> = { "recovered after restart": "Markhor restarted" };

export function QueueBanner(props: { summary: ConversationSummary }): ReactElement | null {
  const { api } = useAppSession();
  const [resume, setResume] = useState<ResumeState>({ kind: "idle" });
  const reason = props.summary.queue_paused_reason;

  if (reason === null) {
    return null;
  }

  async function resumeQueue(): Promise<void> {
    setResume({ kind: "resuming" });

    const result = await api.resumeQueue(props.summary.conversation_id);

    setResume(
      result.kind === "ok"
        ? { kind: "idle" }
        : { kind: "failed", message: describeFailure(result) },
    );
  }

  return (
    <div className="queue-banner" role="status">
      <span className="queue-banner-text">
        <strong>Queue paused</strong> · {REASON_TEXT[reason] ?? reason}. Nothing else runs until you
        resume.
      </span>
      {resume.kind === "failed" && <span className="queue-banner-error">{resume.message}</span>}
      <button
        type="button"
        className="button small"
        disabled={resume.kind === "resuming"}
        onClick={() => void resumeQueue()}
      >
        {resume.kind === "resuming" ? "Resuming…" : "Resume"}
      </button>
    </div>
  );
}
