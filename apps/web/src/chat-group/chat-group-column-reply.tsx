import { useSyncExternalStore, type ReactElement } from "react";

import { MarkdownText } from "../markdown/blocks/markdown-text.tsx";
import { useTranscriptPhase } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { newestAssistantText, previewText, PREVIEW_CHARS } from "./chat-group-reply-preview.ts";

function useNewestReply(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, () => newestAssistantText(store.blocks));
}

/* only the first part is parsed, so long replies still paint fast */
export function ChatGroupColumnReply(props: {
  store: TranscriptStore | null;
  onOpen(): void;
}): ReactElement {
  if (props.store === null) {
    return <p className="chat-group-note">Loading the reply…</p>;
  }

  return <LoadedReply store={props.store} onOpen={props.onOpen} />;
}

function LoadedReply(props: { store: TranscriptStore; onOpen(): void }): ReactElement {
  const { store } = props;
  const phase = useTranscriptPhase(store);
  const reply = useNewestReply(store);

  if (phase.kind === "error") {
    return (
      <p className="chat-group-note" role="alert">
        The reply didn't load: {phase.message}
      </p>
    );
  }

  if (reply === null) {
    return (
      <p className="chat-group-note">
        {phase.kind === "ready" ? "No reply yet." : "Loading the reply…"}
      </p>
    );
  }

  const preview = previewText(reply, PREVIEW_CHARS);

  return (
    <div className="chat-group-reply assistant-text">
      <MarkdownText
        slot={`compare:${store.conversationId}`}
        text={preview.text}
        streaming={false}
      />
      {preview.cut && (
        <p className="chat-group-note">
          The reply continues.{" "}
          <button type="button" className="link-button" onClick={props.onOpen}>
            Open the chat to read it all
          </button>
        </p>
      )}
    </div>
  );
}
