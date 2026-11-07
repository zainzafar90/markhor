import { useLayoutEffect, useRef, useState } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { isSendable, isUploading } from "../attachments/attachment-tile.ts";
import { useStagedTiles } from "../attachments/use-staged-tiles.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatGroupSender } from "../chat-group/chat-group-sender.ts";
import { foldComments, sendTooLong } from "../reply-comments/reply-comment-format.ts";
import {
  registerCommentSender,
  replyTray,
  useReplyComments,
} from "../reply-comments/use-reply-comments.ts";
import { chooseSend, defaultMode } from "../steer/steer-gate.ts";
import { useSteerMode } from "../steer/steer-mode.ts";
import { restoreIntoComposer } from "../steer/steer-restore-composer.ts";
import { useComposerSteer } from "../steer/use-composer-steer.ts";
import { useActiveRunId, useNewestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { useDeclineBeforeSend } from "../approvals/use-decline-before-send.ts";
import { sendChatMessage } from "./composer-send.ts";
import { consumeSubmitted, submittedOf, type Submitted } from "./composer-submit-consume.ts";
import type { ComposerSubmit } from "./composer-submit-state.ts";
import type { ComposerText } from "./use-composer-text.ts";

export type { ComposerSubmit } from "./composer-submit-state.ts";

const TOO_LONG = "Too long to send. Remove a comment or shorten the text.";

function waitingFor(uploading: boolean, chatGroupBlocked: string | null): string | null {
  return uploading ? "Send waits for the uploads to finish." : chatGroupBlocked;
}

/* queue, steer or say why not; never both */
export function useComposerSubmit(input: {
  store: TranscriptStore;
  harness: Harness | null;
  draft: ComposerText;
  model: string | null;
  imagesAsFiles: boolean;
  chatGroup: ChatGroupSender;
  blocked: string | null;
}): ComposerSubmit {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const { store, draft } = input;
  const conversationId = store.conversationId;
  const activeRunId = useActiveRunId(store);
  const declining = useDeclineBeforeSend(store);
  const tiles = useStagedTiles(conversationId);
  const setting = useSteerMode();
  const mode = defaultMode(setting, useNewestAwaiting(store) !== null);
  const [error, setError] = useState<string | null>(null);
  const comments = useReplyComments(conversationId);
  const steerRevision = useRef<number | null>(null);
  const text = foldComments(draft.text, comments);
  const sendable = tiles.filter(isSendable);
  const uploading = tiles.some(isUploading);
  const offline = connection === "offline";
  const steer = useComposerSteer({
    store,
    harness: input.harness,
    text,
    staged: tiles.length,
    onStored: (stored) => {
      if (
        draft.revision() === steerRevision.current &&
        foldComments(draft.read(), replyTray.read(conversationId)) === stored
      ) {
        draft.set("");
        replyTray.clear(conversationId);
      }
    },
    onRestore: (earlier) => restoreIntoComposer(draft, conversationId, earlier),
  });
  const hasContent = draft.text.trim() !== "" || comments.length > 0 || sendable.length > 0;
  const { chatGroup } = input;
  const canSend =
    hasContent &&
    environment !== null &&
    (!uploading || offline) &&
    !chatGroup.sending &&
    chatGroup.blocked === null &&
    input.blocked === null;

  function queue(): void {
    if (!canSend) {
      return;
    }

    if (sendTooLong(text)) {
      setError(TOO_LONG);
      return;
    }

    const images = sendable.some((tile) => tile.kind === "image");
    const extras = {
      attachments: sendable.map((tile) => tile.id),
      images_as_files: input.imagesAsFiles && images,
    };

    const sent = submittedOf(draft.text, tiles, comments, draft.revision());

    if (chatGroup.armed) {
      chatGroup.send(
        { text, attachments: extras.attachments, imagesAsFiles: extras.images_as_files },
        () => finishSend(sent),
      );
      return;
    }

    const result = sendChatMessage(session, store, text, input.model, extras);

    if (result.kind === "failed") {
      setError(result.message);
      return;
    }

    finishSend(sent);
  }

  function finishSend(sent: Submitted): void {
    consumeSubmitted({ conversationId, draft, staging: session.staging, tray: replyTray }, sent);
    setError(null);
    steer.clear();
  }

  /* the text stays until the server stored it */
  function runSteer(runId: string): void {
    if (steerRevision.current !== null || steer.state.kind === "sending") {
      return;
    }

    if (sendTooLong(text)) {
      setError(TOO_LONG);
      return;
    }

    setError(null);
    steerRevision.current = draft.revision();
    void steer.steer(runId, text, input.model).finally(() => {
      steerRevision.current = null;
    });
  }

  const result: ComposerSubmit = {
    canSend,
    waiting: input.blocked ?? waitingFor(uploading && !offline, chatGroup.blocked),
    error,
    mode,
    setting,
    steer,
    submit(other) {
      const choice = chooseSend(steer.gate, mode, other);

      switch (choice.kind) {
        case "queue": {
          declining.run(choice, queue, setError);
          return;
        }
        case "steer": {
          runSteer(choice.runId);
          return;
        }
        case "blocked": {
          setError(choice.reason);
        }
      }
    },
    steerNow() {
      if (steer.gate.kind === "ready") {
        runSteer(steer.gate.runId);
      }
    },
    sendAsNew() {
      steer.clear();
      queue();
    },
    stop() {
      if (activeRunId && environment) {
        steer.stopped(activeRunId);
        session.outbox.interrupt(conversationId, activeRunId, environment.environment_id);
      }
    },
  };
  const latest = useRef(result);

  useLayoutEffect(() => {
    latest.current = result;
  });

  useLayoutEffect(
    () => registerCommentSender(conversationId, () => latest.current.submit(false)),
    [conversationId],
  );

  return result;
}
