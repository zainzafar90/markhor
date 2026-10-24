import { useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";

interface LinePage {
  lines: { seq: number; text: string }[];
  previewLimit: number;
}

async function readLines(
  fixture: string,
  asset: string,
  start: number,
  signal: AbortSignal,
): Promise<LinePage> {
  const response = await fetch(
    `/fixture/lines?${new URLSearchParams({ fixture, asset, start: String(start) })}`,
    { signal },
  );
  if (!response.ok) {
    throw new Error("Preview unavailable");
  }
  const page: unknown = await response.json();
  if (
    typeof page !== "object" ||
    page === null ||
    !("lines" in page) ||
    !Array.isArray(page.lines) ||
    page.lines.length > 40 ||
    page.lines.some((line) => !Number.isInteger(line.seq) || typeof line.text !== "string")
  ) {
    throw new Error("Invalid line page");
  }
  return page as LinePage;
}

export function AssetPreview({
  fixture,
  asset,
  count,
}: {
  fixture: string;
  asset: string;
  count: number;
}) {
  const viewport = useRef<HTMLDivElement>(null);
  const [start, setStart] = useState(0);
  const query = useQuery({
    queryKey: ["asset-lines", fixture, asset, start],
    queryFn: ({ signal }) => readLines(fixture, asset, start, signal),
    gcTime: 0,
    staleTime: Infinity,
    retry: false,
  });
  const virtualizer = useVirtualizer({
    count,
    getScrollElement: () => viewport.current,
    estimateSize: () => 24,
    overscan: 3,
  });

  return (
    <section className="asset-preview" aria-label={`${asset} preview`}>
      <p className="caption">
        Paged preview · {count.toLocaleString()} lines · 512 characters per line
      </p>
      {query.isError && <p role="alert">{query.error.message}</p>}
      <div
        className="code-viewport"
        ref={viewport}
        tabIndex={0}
        aria-label={`Scroll ${asset}`}
        onScroll={(event) =>
          setStart(Math.max(0, Math.floor(event.currentTarget.scrollTop / 240) * 10 - 3))
        }
      >
        <div style={{ height: virtualizer.getTotalSize(), position: "relative" }}>
          {virtualizer.getVirtualItems().map((row) => {
            const line = query.data?.lines.find((item) => item.seq === row.index);
            return (
              <pre
                data-line={row.index}
                key={row.key}
                style={{ position: "absolute", top: row.start, height: 24 }}
              >
                {row.index + 1}　{line?.text ?? "Loading line…"}
              </pre>
            );
          })}
        </div>
      </div>
      <a href={`/fixture/full?${new URLSearchParams({ fixture, asset })}`}>
        Download complete {asset}
      </a>
    </section>
  );
}
