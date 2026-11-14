import { useQueries } from "@tanstack/react-query";
import type { ComponentProps, ReactElement } from "react";

import { useEnvironments } from "../../environments/environments-context.tsx";
import { useImportStatus } from "../../import/use-import-status.ts";
import { chatMoveNote } from "../../transfer/transfer-chat-state.ts";
import { useChatPageSettled } from "../../transcript/view/transcript-hooks.ts";
import { readDismissed } from "../../update/update-dismissed.ts";
import { noticeView } from "../../update/update-notice-model.ts";
import { updateQuery } from "../../update/update-queries.ts";
import { BuildNotice } from "../../update/build-notice.tsx";
import { useBuildFollow } from "../../update/use-build-follow.ts";
import { useUpdateFollow } from "../../update/use-update-follow.ts";
import {
  ImportBanner,
  TerminalWarning,
  TransferChatBanner,
  UpdateNotices,
} from "./conditional-chunks.ts";

/* mounts the chunk once data shows */
export function TransferBannerGate(
  props: ComponentProps<typeof TransferChatBanner>,
): ReactElement | null {
  return chatMoveNote(props.summary.chat_move) === null ? null : <TransferChatBanner {...props} />;
}

type ImportProps = ComponentProps<typeof ImportBanner>;

export function ImportBannerGate(props: ImportProps): ReactElement | null {
  const imported = useImportStatus(props.conversationId, useChatPageSettled(props.store));

  return imported === null ? null : <ImportBanner {...props} />;
}

export function TerminalWarningGate(props: ImportProps): ReactElement | null {
  const imported = useImportStatus(props.conversationId, useChatPageSettled(props.store));

  return imported?.terminal_active ? <TerminalWarning {...props} /> : null;
}

/* update follow stays eager */
export function UpdateNoticesGate(): ReactElement | null {
  const { sessions } = useEnvironments();
  const results = useQueries({ queries: sessions.map(updateQuery) });

  useUpdateFollow(
    sessions,
    results.map((result) => result.data),
  );
  const buildStale = useBuildFollow(sessions);
  const showing = results.some(
    (result, at) =>
      noticeView(result.data, readDismissed(sessions[at]?.environment.key ?? "")) !== null,
  );

  if (buildStale) {
    return <BuildNotice />;
  }

  return showing ? <UpdateNotices /> : null;
}
