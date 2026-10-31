import type { Virtualizer } from "@tanstack/react-virtual";
import { useSyncExternalStore, type ReactElement, type RefObject } from "react";

import { ArrowIcon } from "../art/arrow-icons.tsx";
import { useNewestAwaiting } from "../transcript/view/transcript-hooks.ts";
import { rowIndexOf, type TranscriptRow } from "../transcript/view/transcript-rows.ts";
import type { TranscriptStore } from "../transcript/store/transcript-store.ts";

export function ApprovalChip(props: {
  store: TranscriptStore;
  rows: readonly TranscriptRow[];
  viewport: RefObject<HTMLDivElement | null>;
  virtualizer: Virtualizer<HTMLDivElement, Element>;
}): ReactElement | null {
  const { rows, viewport, virtualizer } = props;
  const newest = useNewestAwaiting(props.store);
  const index = newest === null ? -1 : rowIndexOf(rows, newest);

  const subscribe = (listener: () => void): (() => void) => {
    const element = viewport.current;

    element?.addEventListener("scroll", listener, { passive: true });
    return () => element?.removeEventListener("scroll", listener);
  };

  const below = useSyncExternalStore(subscribe, () => {
    const element = viewport.current;
    const start = virtualizer.measurementsCache[index]?.start;

    return (
      element !== null && start !== undefined && start > element.scrollTop + element.clientHeight
    );
  });

  if (!below) {
    return null;
  }

  return (
    <button
      type="button"
      className="approval-chip"
      onClick={() => virtualizer.scrollToIndex(index, { align: "center" })}
    >
      {props.store.blocks.get(newest ?? "")?.kind === "question"
        ? "Answer needed"
        : "Approval needed"}{" "}
      <ArrowIcon to="down" />
    </button>
  );
}
