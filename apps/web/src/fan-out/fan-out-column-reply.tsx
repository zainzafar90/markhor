import { useSyncExternalStore, type ReactElement } from "react";

import { MarkdownText } from "../markdown/markdown-text.tsx";
import { useTranscriptPhase } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { newestAssistantText, previewText, PREVIEW_CHARS } from "./fan-out-reply-preview.ts";

function useNewestReply(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, () => newestAssistantText(store.blocks));
}

/* only the first part is parsed, so long replies still paint fast */
export function FanOutColumnReply(props: {
  store: TranscriptStore | null;
  onOpen(): void;
}): ReactElement {
  if (props.store === null) {
    return <p className="fan-out-note">Loading the reply…</p>;
  }

  return <LoadedReply store={props.store} onOpen={props.onOpen} />;
}

function LoadedReply(props: { store: TranscriptStore; onOpen(): void }): ReactElement {
  const { store } = props;
  const phase = useTranscriptPhase(store);
  const reply = useNewestReply(store);

  if (phase.kind === "error") {
    return (
      <p className="fan-out-note" role="alert">
        The reply didn't load: {phase.message}
      </p>
    );
  }

  if (reply === null) {
    return (
      <p className="fan-out-note">
        {phase.kind === "ready" ? "No reply yet." : "Loading the reply…"}
      </p>
    );
  }

  const preview = previewText(reply, PREVIEW_CHARS);

  return (
    <div className="fan-out-reply assistant-text">
      <MarkdownText
        slot={`compare:${store.conversationId}`}
        text={preview.text}
        streaming={false}
      />
      {preview.cut && (
        <p className="fan-out-note">
          The reply continues.{" "}
          <button type="button" className="link-button" onClick={props.onOpen}>
            Open the chat to read it all
          </button>
        </p>
      )}
    </div>
  );
}
