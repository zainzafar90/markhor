import {
  memo,
  useMemo,
  useLayoutEffect,
  useRef,
  useState,
  type PointerEvent,
  type ReactElement,
  type RefObject,
} from "react";

import type { TurnGroup } from "../contract/timeline-contract.ts";
import type { FindStore } from "../find/find-types.ts";
import { jumpToOrdinal } from "../transcript/transcript-ordinal.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";
import { TimelinePreview, type PreviewSpot } from "./timeline-preview.tsx";
import { useTimelineShown } from "./timeline-setting.ts";
import { forwardWheel, moveMarkFocus } from "./timeline-strip-input.ts";
import { useFindHits, type FindHits } from "./use-find-hits.ts";
import { useStripSlots } from "./use-strip-slots.ts";
import { useTimelineActive } from "./use-timeline-active.ts";
import { useTimelineTurns } from "./use-timeline-turns.ts";

const NO_GROUPS: readonly TurnGroup[] = [];
/* hover waits, so a pass-over shows nothing */
const PREVIEW_DELAY_MS = 120;

type StripProps = {
  store: TranscriptStore;
  find: FindStore | null;
  viewport: RefObject<HTMLDivElement | null>;
};

function markLabels(groups: readonly TurnGroup[]): string[] {
  let first = 1;

  return groups.map((group) => {
    const label =
      group.turns > 1 ? `Prompts ${first} to ${first + group.turns - 1}` : `Prompt ${first}`;

    first += group.turns;
    return label;
  });
}

function hitState(index: number, hits: FindHits): string | undefined {
  if (hits.current === index) {
    return "current";
  }

  return hits.groups.has(index) ? "match" : undefined;
}

const Strip = memo(function Strip(props: StripProps): ReactElement {
  const { store, find, viewport } = props;
  const strip = useRef<HTMLElement>(null);
  const renders = useRef(0);
  const slots = useStripSlots(strip);
  const state = useTimelineTurns(store, slots);
  const groups = state.kind === "ready" ? state.turns.groups : NO_GROUPS;
  const active = useTimelineActive(viewport, store, groups);
  const hits = useFindHits(find, groups);
  const [spot, setSpot] = useState<PreviewSpot | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const labels = useMemo(() => markLabels(groups), [groups]);
  const turns = state.kind === "ready" ? state.turns.turns : 0;

  /* S14 reads it: renders per streamed token */
  useLayoutEffect(() => {
    renders.current += 1;
    strip.current?.setAttribute("data-renders", String(renders.current));
  });

  function show(group: TurnGroup, button: HTMLElement): void {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      setSpot({ ordinal: group.ordinal, top: button.offsetTop, turns: group.turns });
    }, PREVIEW_DELAY_MS);
  }

  function hide(): void {
    clearTimeout(timer.current);
    setSpot(null);
  }

  function onPointerEnter(event: PointerEvent<HTMLButtonElement>, group: TurnGroup): void {
    if (event.pointerType === "mouse" && event.buttons === 0) {
      show(group, event.currentTarget);
    }
  }

  return (
    <nav
      ref={strip}
      className="timeline-strip"
      aria-label="Chat timeline"
      data-shown={turns >= 2 || undefined}
      onKeyDown={moveMarkFocus}
      onWheel={(event) => forwardWheel(event, viewport.current)}
    >
      {groups.map((group, index) => (
        <button
          key={group.ordinal}
          type="button"
          className="timeline-mark"
          aria-label={labels[index]}
          aria-current={index === active ? "true" : undefined}
          tabIndex={index === (active ?? groups.length - 1) ? 0 : -1}
          data-hit={hitState(index, hits)}
          onClick={() => {
            hide();
            void jumpToOrdinal(store, group.ordinal);
          }}
          onPointerEnter={(event) => onPointerEnter(event, group)}
          onPointerLeave={hide}
          onFocus={(event) => show(group, event.currentTarget)}
          onBlur={hide}
        />
      ))}
      {spot && <TimelinePreview conversationId={store.conversationId} spot={spot} />}
    </nav>
  );
});

/* B17: the setting removes it entirely */
export function TimelineStrip(props: StripProps): ReactElement | null {
  return useTimelineShown() ? <Strip {...props} /> : null;
}
