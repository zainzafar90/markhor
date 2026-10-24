import { useCallback, useSyncExternalStore, type ReactElement } from "react";

import { attentionLabel } from "../approvals/approval-attention.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

const noop = (): void => {};

/* the list can refetch before the stream lands */
export function AttentionChip(props: { store: TranscriptStore | undefined }): ReactElement {
  const { store } = props;
  const subscribe = useCallback(
    (listener: () => void) => store?.blocks.subscribeAny(listener) ?? noop,
    [store],
  );
  const label = useSyncExternalStore(subscribe, () => attentionLabel(store));

  return <span className="attention-chip">{label}</span>;
}
