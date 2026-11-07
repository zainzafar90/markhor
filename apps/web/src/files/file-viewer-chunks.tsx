import { memo, type CSSProperties, type ReactElement, type Ref } from "react";

import { CodeLines } from "../markdown/code/markdown-code-view.tsx";
import type { CodeLine } from "../markdown/parse/markdown-tree.ts";
import {
  CHUNK_LINES,
  chunkCount,
  chunkHasHit,
  chunkSegments,
  type Segment,
} from "./file-chunk-math.ts";
import { textSlice, withoutBreak } from "./file-line-offsets.ts";
import type { HitRange } from "./file-viewer-lines.ts";
import { useToneReach } from "./use-tone-reach.ts";

type Source = {
  text: string;
  tones: readonly CodeLine[] | null;
  total: number;
  range: HitRange | null;
  mark: Ref<HTMLElement>;
};

function SegmentBody(props: { segment: Segment; source: Source }): ReactElement {
  const { segment, source } = props;

  if (source.tones === null) {
    const slice = textSlice(source.text, segment.from, segment.to);

    return <>{segment.hit ? withoutBreak(slice) : slice}</>;
  }

  const lines = source.tones.slice(segment.from, segment.to);
  const more = !segment.hit && segment.to < source.total;

  return (
    <>
      <CodeLines lines={lines} />
      {more && "\n"}
    </>
  );
}

const Chunk = memo(function Chunk(props: Source & { chunk: number }): ReactElement {
  const { chunk } = props;
  const source: Source = props;
  const lines = Math.min(CHUNK_LINES, source.total - chunk * CHUNK_LINES);

  return (
    <span
      className="file-chunk"
      data-hit={chunkHasHit(chunk, source.range)}
      style={{ "--lines": lines } as CSSProperties}
    >
      {chunkSegments(chunk, source.total, source.range).map((segment) =>
        segment.hit ? (
          <span
            key={segment.from}
            className="file-hit"
            ref={segment.from === source.range?.first ? source.mark : undefined}
          >
            <SegmentBody segment={segment} source={source} />
          </span>
        ) : (
          <SegmentBody key={segment.from} segment={segment} source={source} />
        ),
      )}
    </span>
  );
});

/* all chunks stay mounted for native find */
export function ChunkedLines(props: Source): ReactElement {
  const count = chunkCount(props.total);
  const reach = useToneReach(count, props.tones);

  return (
    <>
      {Array.from({ length: count }, (_, chunk) => (
        <Chunk key={chunk} {...props} chunk={chunk} tones={chunk < reach ? props.tones : null} />
      ))}
    </>
  );
}
