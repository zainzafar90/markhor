import { useLayoutEffect, useRef } from "react";

import { registerCommentSender } from "../../reply-comments/use-reply-comments.ts";
import type { ComposerSubmit } from "../composer-submit-state.ts";

export function useCommentSender(conversationId: string, result: ComposerSubmit): void {
  const latest = useRef(result);

  useLayoutEffect(() => {
    latest.current = result;
  });

  useLayoutEffect(
    () => registerCommentSender(conversationId, () => latest.current.submit(false)),
    [conversationId],
  );
}
