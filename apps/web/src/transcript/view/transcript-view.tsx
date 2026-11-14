import { type ReactElement, type ReactNode } from "react";

import { ApprovalChip } from "../../approvals/approval-chip.tsx";
import { AwayBanner } from "../../deck/away/away-banner.tsx";
import { useAwayDivider } from "../../deck/away/use-away-divider.ts";
import { UnsentResend } from "../../retry-edit/unsent-resend.tsx";
import { PendingSends } from "../../send/pending-sends.tsx";
import type { FindStore } from "../../find/find-types.ts";
import { LazyFindBar } from "../../find/find-bar-lazy.tsx";
import { useTranscriptFind } from "../../find/use-transcript-find.ts";
import { CodeRunContext } from "../../markdown/code/code-run.ts";
import { TimelineStrip } from "../../timeline/timeline-strip.tsx";
import {
  useActiveRunId,
  useBlockOrder,
  useNewestAwaiting,
  useTranscriptPhase,
} from "./transcript-hooks.ts";
import type { TranscriptPhase } from "../run/transcript-phase.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";
import { isFocused, RowBody } from "./transcript-row-body.tsx";
import { JumpBottomButton } from "../jump/jump-bottom-button.tsx";
import { TranscriptTail } from "./transcript-tail.tsx";
import { useOpenGroups } from "../tool/use-open-groups.ts";
import { useFoldAnchor } from "../fold/use-fold-anchor.ts";
import { useWaitingKind } from "../waiting/use-waiting-kind.ts";
import { ActivityLine } from "../activity/activity-line.tsx";
import { useToolDisplayOrder } from "../../feel/use-tool-display-order.ts";
import { useGroupSlots, useTranscriptRows, useTurnFolds } from "../fold/use-transcript-rows.ts";
import { useRewoundFold } from "../fold/use-rewound-fold.ts";
import { useRunCommand } from "../tool/use-run-command.ts";
import { useTranscriptScroll } from "./use-transcript-scroll.ts";

function Retry(props: { label: string; onRetry(): void }): ReactElement {
  return (
    <span role="alert">
      {props.label} ·{" "}
      <button type="button" className="link-button" onClick={props.onRetry}>
        Try again
      </button>
    </span>
  );
}

function OlderEdge(props: {
  phase: Extract<TranscriptPhase, { kind: "ready" }>;
  onLoadOlder(): void;
}): ReactElement | null {
  const { older, hasOlder } = props.phase;

  if (older.kind === "loading") {
    return <span role="status">Loading older messages…</span>;
  }

  if (older.kind === "failed") {
    return (
      <Retry
        label={`Older messages failed to load: ${older.message}`}
        onRetry={props.onLoadOlder}
      />
    );
  }

  return hasOlder ? (
    <button type="button" className="link-button" onClick={props.onLoadOlder}>
      Load older messages
    </button>
  ) : null;
}

function TranscriptEdge(props: {
  store: TranscriptStore;
  phase: TranscriptPhase;
  onLoadOlder(): void;
}): ReactElement {
  const { phase } = props;

  return (
    <div className="history-edge">
      {phase.kind === "loading" && <span role="status">Loading conversation…</span>}
      {phase.kind === "error" && (
        <Retry
          label={`The conversation failed to load: ${phase.message}`}
          onRetry={() => void props.store.load()}
        />
      )}
      {phase.kind === "ready" && <OlderEdge phase={phase} onLoadOlder={props.onLoadOlder} />}
    </div>
  );
}

export function TranscriptView(props: {
  store: TranscriptStore;
  find: FindStore | null;
  /* desktop: after the last block, inside the column */
  trailing?: ReactNode;
  /* under the last message */
  tail?: ReactNode;
}): ReactElement {
  const { store, find } = props;
  const order = useToolDisplayOrder(store, useBlockOrder(store), find);
  const phase = useTranscriptPhase(store);
  const activeRunId = useActiveRunId(store);
  const awaiting = useNewestAwaiting(store) !== null;
  const waiting = useWaitingKind(store);
  const runCommand = useRunCommand(store);
  const rewound = useRewoundFold(store, order);
  const turns = useTurnFolds(store, order, rewound.fold);
  const slots = useGroupSlots(store, order, turns);
  const groups = useOpenGroups(store, slots);
  const { rows, reveal, toggleTurn } = useTranscriptRows(
    store,
    order,
    slots,
    groups,
    rewound.fold,
    turns,
  );
  const scroll = useTranscriptScroll(store, rows, reveal);
  const divider = useAwayDivider(store, rows);

  /* before find: its scroll must run last */
  useFoldAnchor(rows, scroll);
  useTranscriptFind(find, store, rows, scroll, reveal);

  const {
    viewport,
    column,
    virtualizer,
    canvas,
    focus,
    intent,
    loadOlder,
    toLatest,
    toBottom,
    onScroll,
  } = scroll;

  return (
    <div className="transcript-frame">
      {find && <LazyFindBar find={find} />}
      <TimelineStrip store={store} find={find} viewport={viewport} />
      <div
        className="transcript"
        ref={viewport}
        onScroll={onScroll}
        {...intent}
        tabIndex={0}
        role="log"
        aria-label="Conversation transcript"
        data-loaded-blocks={order.length}
        data-conversation-id={store.conversationId}
        data-phase={phase.kind}
      >
        <div className="transcript-column" ref={column}>
          <TranscriptEdge store={store} phase={phase} onLoadOlder={loadOlder} />
          {phase.kind === "syncing" && (
            <div className="transcript-syncing" role="status">
              <span>Syncing…</span>
            </div>
          )}
          <CodeRunContext value={runCommand}>
            <div className="transcript-canvas" ref={canvas}>
              {virtualizer.getVirtualItems().map((item) => {
                const row = rows[item.index];

                return (
                  <div
                    key={item.key}
                    className="transcript-row"
                    data-index={item.index}
                    data-block-id={row?.key}
                    data-focused={isFocused(row, focus) ? "true" : undefined}
                    ref={virtualizer.measureElement}
                  >
                    {divider?.key === row?.key && divider !== null && (
                      <AwayBanner since={divider.since} />
                    )}
                    {row && (
                      <RowBody
                        store={store}
                        row={row}
                        onToggle={groups.toggle}
                        onShow={rewound.toggle}
                        onToggleTurn={toggleTurn}
                      />
                    )}
                  </div>
                );
              })}
            </div>
          </CodeRunContext>
          {props.trailing}
          <TranscriptTail
            store={store}
            order={order}
            phase={phase}
            activeRunId={activeRunId}
            awaiting={awaiting}
            working={waiting === "working"}
            queued={waiting === "queued"}
            tail={waiting === "queued" ? null : props.tail}
          />
          <PendingSends store={store} />
          {waiting === "queued" && (
            <ActivityLine
              store={store}
              runId={null}
              turnId=""
              queued
              startedAt={null}
              joined={props.tail}
            />
          )}
          <UnsentResend store={store} />
          <ApprovalChip store={store} rows={rows} viewport={viewport} virtualizer={virtualizer} />
          {phase.kind === "ready" && phase.window === "history" && (
            <div className="history-newer">
              <span>Showing older messages.</span>{" "}
              <button type="button" className="link-button" onClick={toLatest}>
                Jump to latest
              </button>
            </div>
          )}
        </div>
      </div>
      <JumpBottomButton viewport={viewport} working={activeRunId !== null} onJump={toBottom} />
    </div>
  );
}
