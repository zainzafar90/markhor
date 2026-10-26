import { useQuery } from "@tanstack/react-query";
import { useState } from "react";

import { apiValue } from "../api/api-value.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession, useSyncSnapshot } from "../app/app-context.tsx";
import { insertIntoComposer } from "../composer/composer-insert.ts";
import { rewindPreviewKey } from "../environments/env-query-keys.ts";
import type { RewindPreview } from "../contract/rewind-contract.ts";
import type { RewindReply } from "../contract/rewind-reply-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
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
};

/* the preview decides what is offered; the server decides what happens */
export function useRewindDialog(
  store: TranscriptStore,
  blockId: string,
  onDone: () => void,
  options: RewindDialogOptions = {},
): RewindDialogState {
  const session = useAppSession();
  const { connection } = useSyncSnapshot();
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
    if (!preview || !choices) {
      return;
    }

    setSubmit({ kind: "working", mode });

    const paths = mode === "chat_only" ? undefined : choices.ticked;
    const failed = await send(mode, paths);

    if (failed === null) {
      onDone();
    } else {
      setSubmit({ kind: "failed", message: failed });
    }
  }

  /* null: it worked */
  async function send(mode: RewindMode, paths: string[] | undefined): Promise<string | null> {
    if (!preview || !prepared) {
      return "The preview is not loaded";
    }

    const files =
      preview.files.state === "available"
        ? preview.files.files
            .filter((file) => paths?.includes(file.path))
            .map(({ path, identity }) => ({ path, identity }))
        : [];

    if (mode === "files_only") {
      const restored = await session.api.restoreFiles(chat, {
        request_id: uuidV7(),
        run_id: preview.run_id,
        paths: files,
      });

      return restored.kind === "ok" ? null : describeFailure(restored);
    }

    const result = await session.api.rewind(chat, {
      command_id: uuidV7(),
      block_id: blockId,
      expected: prepared.expected,
      ...(paths !== undefined && { files }),
    });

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
    blocked: connection === "connected" ? null : "Not connected",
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
