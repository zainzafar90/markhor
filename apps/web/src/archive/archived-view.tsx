import { useQueries, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactElement } from "react";

import type { AppSession } from "../app/app-session.ts";
import { StateArt, ZEN_GARDEN } from "../art/state-art.tsx";
import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { relativeTime } from "../conversations/relative-time.ts";
import { archivedQuery } from "../conversations/use-conversations.ts";
import { useNow } from "../conversations/use-now.ts";
import { staleKeys } from "../environments/env-invalidation.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { workspaceErrorCopy } from "../errors/workspace-error-copy.ts";
import { PaneHeader } from "../shell/pane-header.tsx";
import { MovedAwayActions } from "../transfer/moved-away-actions.tsx";
import { chatMoveNote } from "../transfer/transfer-chat-state.ts";

type Entry = { session: AppSession; chat: ConversationSummary };

function ArchivedRow(props: {
  entry: Entry;
  multi: boolean;
  now: number;
  onOpen(id: string): void;
}) {
  const queryClient = useQueryClient();
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const { session, chat } = props.entry;
  const note = chatMoveNote(chat.chat_move);

  function unarchive(): void {
    setBusy(true);
    void session.api.unarchiveConversation(chat.conversation_id).then((result) => {
      setBusy(false);

      if (result.kind !== "ok") {
        setProblem(workspaceErrorCopy(result, { envLabel: session.environment.label }));
        return;
      }

      staleKeys(session.environment.key, null).forEach(
        (queryKey) => void queryClient.invalidateQueries({ queryKey }),
      );
      props.onOpen(chat.conversation_id);
    });
  }

  return (
    <li className="archived-item">
      <span className="archived-title">{chat.title}</span>
      {props.multi && <span className="env-tag">{session.environment.label}</span>}
      <span className="muted tabular">{relativeTime(chat.last_activity_at, props.now)}</span>
      {note?.kind === "moved-away" ? (
        <>
          <span className="muted">Moved to {note.machine}</span>
          <MovedAwayActions
            title={chat.title}
            envKey={session.environment.key}
            otherId={note.otherId}
            onOpenChat={props.onOpen}
          />
        </>
      ) : (
        <button type="button" className="button small" disabled={busy} onClick={unarchive}>
          {busy ? "Unarchiving…" : "Unarchive"}
        </button>
      )}
      {problem && (
        <p className="form-error" role="alert">
          {problem}
        </p>
      )}
    </li>
  );
}

export function ArchivedView(props: {
  onOpenDrawer: (() => void) | null;
  onOpen(id: string): void;
}): ReactElement {
  const { sessions } = useEnvironments();
  const now = useNow();
  const queries = useQueries({ queries: sessions.map(archivedQuery) });
  const entries = sessions
    .flatMap((session, index) => (queries[index]?.data ?? []).map((chat) => ({ session, chat })))
    .toSorted((left, right) =>
      right.chat.last_activity_at.localeCompare(left.chat.last_activity_at),
    );
  const failed = queries.flatMap((query, index) =>
    query.isError ? [sessions[index]?.environment.label] : [],
  );

  return (
    <>
      <PaneHeader title="Archived chats" onOpenDrawer={props.onOpenDrawer} />
      <div className="view-body">
        <p className="view-note">
          Archived chats are hidden from the sidebar. Unarchive one to bring it back.
        </p>
        {queries.some((query) => query.isPending) && <p className="view-note">Loading…</p>}
        {failed.length > 0 && (
          <p className="view-note">
            Couldn't reach {failed.join(", ")}; its archived chats show when it's back.
          </p>
        )}
        {entries.length === 0 && queries.every((query) => !query.isPending) ? (
          <StateArt art={ZEN_GARDEN} title="Nothing archived" className="view-state" />
        ) : (
          <ul className="archived-list">
            {entries.map((entry) => (
              <ArchivedRow
                key={entry.chat.conversation_id}
                entry={entry}
                multi={sessions.length > 1}
                now={now}
                onOpen={props.onOpen}
              />
            ))}
          </ul>
        )}
      </div>
    </>
  );
}
