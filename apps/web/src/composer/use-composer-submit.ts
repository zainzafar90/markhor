import { useLayoutEffect, useRef, useState } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { isSendable, isUploading } from "../attachments/attachment-tile.ts";
import { useStagedTiles } from "../attachments/use-staged-tiles.ts";
import type { AcpAgent } from "../contract/agent/acp-agent-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatGroupSender } from "../chat-group/chat-group-sender.ts";
import { foldComments } from "../reply-comments/reply-comment-format.ts";
import {
  registerCommentSender,
  dropComments,
  replyTray,
  useReplyComments,
} from "../reply-comments/use-reply-comments.ts";
import { chooseSend, defaultMode } from "../steer/steer-gate.ts";
import { useSteerMode } from "../steer/steer-mode.ts";
import { cleanupAfterStored } from "../steer/stored/steer-stored.ts";
import { restoreIntoComposer } from "../steer/restore/steer-restore-composer.ts";
import { useComposerStop } from "./stop/use-composer-stop.ts";
import { useComposerSteer } from "../steer/use-composer-steer.ts";
import { useActiveRunId, useNewestAwaiting } from "../transcript/view/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { useDeclineBeforeSend } from "../approvals/use-decline-before-send.ts";
import { useSendGate } from "../send/route/use-send-gate.ts";
import { sendChatMessage } from "./composer-send.ts";
import { takeSkipIdleCompaction } from "../cache-notice/idle-compaction-decision.ts";
import { checkQueue, waitingFor } from "./composer-submit-check.ts";
import { consumeSubmitted, submittedOf, type Submitted } from "./composer-submit-consume.ts";
import { recordSent } from "./quick/quick-store.ts";
import type { ComposerSubmit } from "./composer-submit-state.ts";
import type { ComposerText } from "./use-composer-text.ts";

/* queue, steer or say why not; never both */
export function useComposerSubmit(input: {
  store: TranscriptStore;
  harness: Harness | null;
  acpAgent?: AcpAgent | undefined;
  draft: ComposerText;
  model: string | null;
  imagesAsFiles: boolean;
  chatGroup: ChatGroupSender;
  blocked: string | null;
}): ComposerSubmit {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const { store, draft, chatGroup } = input;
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
    acpAgent: input.acpAgent,
    text,
    staged: tiles.length,
    onStored: (stored) => {
      const done = cleanupAfterStored(
        draft.read(),
        draft.revision() === steerRevision.current,
        replyTray.read(conversationId),
        stored,
      );

      if (done.clearDraft) {
        draft.clear();
      }

      dropComments(conversationId, done.commentIds);
    },
    onRestore: (earlier) => restoreIntoComposer(draft, conversationId, earlier),
  });
  const stop = useComposerStop({
    conversationId,
    environmentId: environment?.environment_id ?? null,
    runId: activeRunId,
    onFailed: setError,
  });
  const hasContent = draft.text.trim() !== "" || comments.length > 0 || sendable.length > 0;
  const gate = useSendGate(store, hasContent);
  const canSend =
    hasContent &&
    gate.open &&
    (!uploading || offline) &&
    !chatGroup.sending &&
    !declining.busy &&
    chatGroup.blocked === null &&
    input.blocked === null;

  function passes(allowed: boolean): boolean {
    const check = checkQueue(allowed, text);

    if (check.kind === "error") {
      setError(check.message);
    }

    return check.kind === "ok";
  }

  function queue(): void {
    if (!passes(canSend)) {
      return;
    }

    const extras = {
      attachments: sendable.map((tile) => tile.id),
      images_as_files: input.imagesAsFiles && sendable.some((tile) => tile.kind === "image"),
    };

    const sent = submittedOf(draft.text, tiles, comments, draft.revision());

    if (chatGroup.armed) {
      const payload = {
        text,
        attachments: extras.attachments,
        imagesAsFiles: extras.images_as_files,
      };
      const refusal = chatGroup.refuse(payload);

      if (refusal !== null) {
        setError(refusal);
        return;
      }

      chatGroup.send(payload, () => finishSend(sent));
      return;
    }

    const result = sendChatMessage(session, store, text, input.model, {
      ...extras,
      ...(takeSkipIdleCompaction(store.conversationId) && { skip_idle_compaction: true }),
    });

    if (result.kind === "failed") {
      setError(result.message);
      return;
    }

    finishSend(sent);
  }

  function finishSend(sent: Submitted): void {
    recordSent(text);
    consumeSubmitted(
      { conversationId, draft, staging: session.staging, tray: { remove: dropComments } },
      sent,
    );
    setError(null);
    steer.clear();
  }

  /* the text stays until the server stored it */
  function runSteer(runId: string): void {
    if (steerRevision.current !== null || steer.state.kind === "sending") {
      return;
    }

    if (!passes(true)) {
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
    waiting: input.blocked ?? waitingFor(uploading && !offline, chatGroup.blocked ?? gate.reason),
    error,
    mode,
    setting,
    steer,
    submit(other) {
      const choice = chooseSend(steer.gate, mode, other);

      switch (choice.kind) {
        case "queue": {
          if (passes(canSend)) {
            declining.run(choice, queue, setError);
          }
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
    stop: stop.stop,
    stopPending: stop.pending,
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
