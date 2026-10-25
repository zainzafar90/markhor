import { useState } from "react";

import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { isSendable, isUploading } from "../attachments/attachment-tile.ts";
import { useStagedTiles } from "../attachments/use-staged-tiles.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { chooseSend, defaultMode, type SteerMode } from "../steer/steer-gate.ts";
import { useSteerMode } from "../steer/steer-mode.ts";
import { useComposerSteer, type ComposerSteer } from "../steer/use-composer-steer.ts";
import { useActiveRunId, useNewestAwaiting } from "../transcript/transcript-hooks.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { sendChatMessage } from "./composer-send.ts";
import type { ComposerText } from "./use-composer-text.ts";

export type ComposerSubmit = {
  canSend: boolean;
  /* why Send waits, when it does */
  waiting: string | null;
  error: string | null;
  /* the default now; setting: the saved choice */
  mode: SteerMode;
  setting: SteerMode;
  steer: ComposerSteer;
  submit(other: boolean): void;
  steerNow(): void;
  sendAsNew(): void;
  stop(): void;
};

/* queue, steer or say why not; never both */
export function useComposerSubmit(input: {
  store: TranscriptStore;
  harness: Harness | null;
  draft: ComposerText;
  model: string | null;
  imagesAsFiles: boolean;
}): ComposerSubmit {
  const session = useAppSession();
  const { environment, connection } = useSyncSnapshot();
  const { store, draft } = input;
  const conversationId = store.conversationId;
  const activeRunId = useActiveRunId(store);
  const tiles = useStagedTiles(conversationId);
  const setting = useSteerMode();
  const mode = defaultMode(setting, useNewestAwaiting(store) !== null);
  const [error, setError] = useState<string | null>(null);
  const sendable = tiles.filter(isSendable);
  const uploading = tiles.some(isUploading);
  const offline = connection === "offline";
  const steer = useComposerSteer({
    store,
    harness: input.harness,
    text: draft.text,
    staged: tiles.length,
  });
  const hasContent = draft.text.trim() !== "" || sendable.length > 0;
  const canSend = hasContent && environment !== null && (!uploading || offline);

  function queue(): void {
    if (!canSend) {
      return;
    }

    const images = sendable.some((tile) => tile.kind === "image");
    const result = sendChatMessage(session, store, draft.text, input.model, {
      attachments: sendable.map((tile) => tile.id),
      images_as_files: input.imagesAsFiles && images,
    });

    if (result.kind === "failed") {
      setError(result.message);
      return;
    }

    session.staging.take(conversationId);
    draft.set("");
    setError(null);
    steer.clear();
  }

  /* the text stays until the server stored it */
  function runSteer(runId: string): void {
    const text = draft.text;

    setError(null);
    void steer.steer(runId, text, input.model).then((stored) => {
      if (stored && draft.read() === text) {
        draft.set("");
      }
    });
  }

  return {
    canSend,
    waiting: uploading && !offline ? "Send waits for the uploads to finish." : null,
    error,
    mode,
    setting,
    steer,
    submit(other) {
      const choice = chooseSend(steer.gate, mode, other);

      switch (choice.kind) {
        case "queue": {
          queue();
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
}
