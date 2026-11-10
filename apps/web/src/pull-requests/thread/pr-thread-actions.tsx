import { useQuery } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import type { PrThread } from "../../contract/git/pull-request-conversation-contract.ts";
import { findDraft } from "../write/pr-draft-model.ts";
import { prDraftsQuery } from "../write/pr-draft-queries.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { PrThreadReply } from "./pr-thread-reply.tsx";
import { usePrWriter } from "../write/pr-write-state.ts";
import "../../styles/pr-comment.css";

function useHasReplyDraft(threadId: string): boolean {
  const session = useAppSession();
  const { projectId, number } = usePrScope();
  const query = useQuery(prDraftsQuery(session, projectId, number));
  const load = query.data;

  if (load?.kind !== "ok") {
    return false;
  }

  return (findDraft(load.list.drafts, "reply", threadId)?.text ?? "") !== "";
}

function resolveLabel(thread: PrThread, sending: boolean): string {
  if (sending) {
    return "Working…";
  }

  return thread.resolved ? "Unresolve" : "Resolve";
}

/* resolve only when the host allows */
export function PrThreadActions(props: { thread: PrThread }): ReactElement {
  const { thread } = props;
  const scope = usePrScope();
  const writer = usePrWriter();
  const [replying, setReplying] = useState(false);
  const hasDraft = useHasReplyDraft(thread.id);
  const sending = writer.state.kind === "sending";

  return (
    <div className="pr-thread-actions">
      <div className="pr-thread-buttons">
        <button
          type="button"
          className="button small"
          aria-expanded={replying}
          onClick={() => setReplying(!replying)}
        >
          {hasDraft && !replying ? "Reply (draft)" : "Reply"}
        </button>
        {thread.can_resolve && (
          <button
            type="button"
            className="button small"
            disabled={!scope.online || sending}
            title={scope.online ? undefined : `${scope.envLabel} is offline.`}
            onClick={() =>
              void writer.send(
                { kind: "resolve", thread_id: thread.id, resolved: !thread.resolved },
                scope.head,
              )
            }
          >
            {resolveLabel(thread, sending)}
          </button>
        )}
      </div>
      <div className="pr-failure-slot">
        {writer.state.kind === "failed" && (
          <p className="pr-failure" role="alert">
            {writer.state.message}
          </p>
        )}
      </div>
      {replying && <PrThreadReply threadId={thread.id} onClose={() => setReplying(false)} />}
    </div>
  );
}
