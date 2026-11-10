/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts preparePullRequestThread */
import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState, type ReactElement } from "react";

import { uuidV7 } from "../../api/uuid-v7.ts";
import { useAppSession } from "../../app/app-context.tsx";
import { createRefresh } from "../../conversations/conversation-create-refresh.ts";
import { selectConversation } from "../../conversations/use-selected-conversation.ts";
import { usePrScope } from "../pane/pr-scope.ts";
import { PrOpenChatDialog } from "./pr-open-chat-dialog.tsx";
import { OPEN_CHAT_NOTE, openPrChat } from "./pr-open-chat.ts";
import "../../styles/pr-manage.css";

type OpenState = { kind: "idle" } | { kind: "opening" } | { kind: "failed"; message: string };

/* failed open keeps its chat id */
export function PrOpenChatButton(): ReactElement {
  const { projectId, number, head, envLabel, online, detail } = usePrScope();
  const session = useAppSession();
  const client = useQueryClient();
  const chatId = useRef(uuidV7());
  const [state, setState] = useState<OpenState>({ kind: "idle" });
  const [asking, setAsking] = useState(false);
  const opening = state.kind === "opening";

  async function open(): Promise<void> {
    setState({ kind: "opening" });

    const outcome = await openPrChat(
      session.api,
      { projectId, number, head, conversationId: chatId.current },
      { envLabel },
    );

    if (outcome.kind === "opened") {
      const id = outcome.reply.conversation_id;

      chatId.current = uuidV7();
      await client.invalidateQueries({
        predicate: createRefresh(session.environment.key, projectId, id),
      });
      setState({ kind: "idle" });
      setAsking(false);
      selectConversation(id);

      return;
    }

    if (outcome.kind === "unauthorized") {
      session.reportUnauthorized();
    }

    setState({
      kind: "failed",
      message: outcome.kind === "failed" ? outcome.message : "Not authorized",
    });
  }

  return (
    <div className="pr-rerun">
      <button
        type="button"
        className="button small"
        disabled={!online || opening}
        title={online ? undefined : `${envLabel} is offline.`}
        onClick={() => setAsking(true)}
      >
        Open in a worktree chat
      </button>
      <span className="panel-muted">{OPEN_CHAT_NOTE}</span>
      {asking && (
        <PrOpenChatDialog
          header={detail.header}
          opening={opening}
          failure={state.kind === "failed" ? state.message : null}
          onOpen={() => void open()}
          onClose={() => setAsking(false)}
        />
      )}
    </div>
  );
}
