import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure, type ApiResult } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { useOfflineReason } from "../connection/use-offline-reason.ts";
import { rewindPreviewKey } from "../environments/env-query-keys.ts";
import type { RewindPreview, RewindRequest } from "../contract/transfer/rewind-contract.ts";
import type { RewindReply } from "../contract/transfer/rewind-reply-contract.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";
import { rewindChoices, type RewindChoices } from "./rewind-choices.ts";
import { prepareRewind, type PreparedRewind } from "./rewind-preview.ts";

export type RewindMode = "chat_and_files" | "chat_only" | "files_only";

export type RewindSubmit =
  | { kind: "idle" }
  | { kind: "working"; mode: RewindMode }
  | { kind: "failed"; message: string };

export type RewindDialogState = {
  preview: RewindPreview | null;
  loading: boolean;
  error: string | null;
  choices: RewindChoices | null;
  unticked: ReadonlySet<string>;
  submit: RewindSubmit;
  /* why nothing can be sent right now, or null */
  blocked: string | null;
  toggle(path: string): void;
  retry(): void;
  run(mode: RewindMode): void;
};

export type RewindDialogOptions = {
  /* a preview the caller already read: no second fetch */
  prepared?: PreparedRewind | undefined;
  /* instead of filling the composer */
  onRewound?: ((reply: RewindReply) => void) | undefined;
  /* instead of calling the api, so the caller can keep the request first */
  rewind?: ((request: RewindRequest) => Promise<ApiResult<RewindReply>>) | undefined;
};

/* the preview decides what is offered; the server decides what happens */
export function useRewindDialog(
  store: TranscriptStore,
  blockId: string,
  onDone: () => void,
  options: RewindDialogOptions = {},
): RewindDialogState {
  const session = useAppSession();
  const blocked = useOfflineReason();
  const chat = store.conversationId;
  const [unticked, setUnticked] = useState<ReadonlySet<string>>(new Set());
  const [submit, setSubmit] = useState<RewindSubmit>({ kind: "idle" });
  const query = useQuery({
    queryKey: rewindPreviewKey(session.environment.key, chat, blockId),
    queryFn: () =>
      prepareRewind(store.blocks, () =>
        apiValue(session, session.api.previewRewind(chat, blockId)),
      ),
    ...(options.prepared !== undefined && { initialData: options.prepared }),
    gcTime: 0,
    staleTime: options.prepared === undefined ? 0 : Infinity,
    retry: false,
  });
  const prepared = query.data;
  const preview = prepared?.preview ?? null;
  const choices = preview && rewindChoices(preview, unticked);

  async function run(mode: RewindMode): Promise<void> {
    if (!prepared || !choices) {
      return;
    }

    setSubmit({ kind: "working", mode });

    const paths = mode === "chat_only" ? undefined : choices.ticked;
    const failed = await send(prepared, mode, paths);

    if (failed === null) {
      onDone();
    } else {
      setSubmit({ kind: "failed", message: failed });
    }
  }

  /* null: it worked */
  async function send(
    ready: PreparedRewind,
    mode: RewindMode,
    paths: string[] | undefined,
  ): Promise<string | null> {
    const shown = ready.preview;
    const files =
      shown.files.state === "available"
        ? shown.files.files
            .filter((file) => paths?.includes(file.path))
            .map(({ path, identity }) => ({ path, identity }))
        : [];

    if (mode === "files_only") {
      const restored = await session.api.restoreFiles(chat, {
        request_id: uuidV7(),
        run_id: shown.run_id,
        paths: files,
      });

      return restored.kind === "ok" ? null : describeFailure(restored);
    }

    const request = {
      command_id: uuidV7(),
      block_id: blockId,
      expected: ready.expected,
      ...(paths !== undefined && { files }),
    };
    const result = await (options.rewind ?? ((body) => session.api.rewind(chat, body)))(request);

    if (result.kind !== "ok") {
      return describeFailure(result);
    }

    if (options.onRewound) {
      options.onRewound(result.value);
    } else {
      insertIntoComposer(chat, result.value.text);
    }

    return null;
  }

  return {
    preview,
    loading: query.isPending,
    error: query.error?.message ?? null,
    choices,
    unticked,
    submit,
    blocked,
    toggle: (path) =>
      setUnticked((now) => {
        const next = new Set(now);

        if (!next.delete(path)) {
          next.add(path);
        }

        return next;
      }),
    retry: () => void query.refetch(),
    run: (mode) => void run(mode),
  };
}
