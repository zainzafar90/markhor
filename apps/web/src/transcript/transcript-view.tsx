const MESSAGE_COUNTS: Record<string, string> = { F1: "1,000", F2: "50,000", F3: "50,004" };

import { useTranscriptScroll } from "./use-transcript-scroll";
import { useHistoryPages } from "./use-history-pages";
import { TranscriptBlock } from "./transcript-block";
import { BaselineTools } from "./baseline-tools";

export function TranscriptView({ fixture }: { fixture: string }) {
  const history = useHistoryPages(fixture);
  const blocks = history.data?.pages.flatMap((page) => page.blocks) ?? [];
  const { viewport, virtualizer, notice, loadOlder } = useTranscriptScroll(
    blocks,
    fixture,
    history,
  );

  return (
    <>
      <div className="history-toolbar">
        <span>{MESSAGE_COUNTS[fixture]} messages · synthetic history</span>
        <button onClick={loadOlder} disabled={!history.hasPreviousPage || history.isFetching}>
          Load older
        </button>
      </div>
      {notice && (
        <p role="status" className="notice">
          {notice}
        </p>
      )}
      {history.isPending && (
        <p role="status" className="notice">
          Loading recent history…
        </p>
      )}
      {history.isError && (
        <div role="alert" className="notice">
          {history.error.message} <button onClick={() => history.refetch()}>Try again</button>
        </div>
      )}
      {!history.isPending && !history.isError && !blocks.length && (
        <p className="notice">No transcript yet.</p>
      )}
      <div
        className="transcript-viewport"
        ref={viewport}
        tabIndex={0}
        aria-label="Conversation transcript"
        data-loaded-blocks={blocks.length}
        data-pages={history.data?.pages.length ?? 0}
      >
        <div className="transcript-canvas" style={{ height: virtualizer.getTotalSize() }}>
          {virtualizer.getVirtualItems().map((row) => (
            <div
              className="transcript-row"
              key={row.key}
              data-index={row.index}
              data-block-id={blocks[row.index].id}
              ref={virtualizer.measureElement}
              style={{ transform: `translateY(${row.start}px)` }}
            >
              <TranscriptBlock fixture={fixture} block={blocks[row.index]} />
            </div>
          ))}
        </div>
      </div>
      <BaselineTools viewport={viewport} fixture={fixture} />
    </>
  );
}
