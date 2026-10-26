import { lazy, Suspense, useState, type ReactElement } from "react";

import { useChatEnvKey } from "./use-chat-env.ts";

const TransferSheet = lazy(() =>
  import("./transfer-sheet.tsx").then((module) => ({ default: module.TransferSheet })),
);

const NOT_LOADED = "The new chat has not loaded yet";

/* Open goes to the new chat; Move back starts a new move in the other direction */
export function MovedAwayActions(props: {
  title: string;
  /* where the moved-away chat lives */
  envKey: string;
  otherId: string | null;
  onOpenChat(conversationId: string): void;
}): ReactElement {
  const { otherId } = props;
  const otherEnvKey = useChatEnvKey(otherId);
  const [back, setBack] = useState(false);
  const backReason = otherEnvKey === null ? NOT_LOADED : null;

  return (
    <>
      {otherId !== null && (
        <button type="button" className="button small" onClick={() => props.onOpenChat(otherId)}>
          Open
        </button>
      )}
      <button
        type="button"
        className="button small"
        aria-disabled={backReason !== null}
        title={backReason ?? undefined}
        onClick={() => backReason === null && setBack(true)}
      >
        Move back
      </button>
      {back && otherId !== null && otherEnvKey !== null && (
        <Suspense fallback={null}>
          <TransferSheet
            conversationId={otherId}
            title={props.title}
            sourceEnvKey={otherEnvKey}
            fixedTargetKey={props.envKey}
            resume={null}
            onOpenChat={props.onOpenChat}
            onClose={() => setBack(false)}
          />
        </Suspense>
      )}
    </>
  );
}
