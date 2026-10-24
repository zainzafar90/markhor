import { useState } from "react";
import type { RefObject } from "react";
import { baselineSnapshot } from "./baseline-metrics";
import { scrollTrace } from "./scroll-trace";

export function BaselineTools({
  viewport,
  fixture,
}: {
  viewport: RefObject<HTMLDivElement | null>;
  fixture: string;
}) {
  const [result, setResult] = useState("No measurements captured");
  const [running, setRunning] = useState(false);

  function snapshot(scrollSample?: object) {
    const node = viewport.current;
    setResult(
      JSON.stringify({
        fixture,
        ...baselineSnapshot(),
        loadedBlocks: node?.dataset.loadedBlocks,
        mountedBlocks: node?.querySelectorAll("[data-block-id]").length,
        trace: scrollSample,
      }),
    );
  }

  async function trace() {
    if (!viewport.current) {
      return;
    }
    setRunning(true);
    const scrollSample = await scrollTrace(viewport.current);
    snapshot(scrollSample);
    setRunning(false);
  }

  return (
    <details className="baseline-tools">
      <summary>Baseline measurements</summary>
      <button onClick={() => snapshot()}>Capture measurements</button>{" "}
      <button onClick={trace} disabled={running}>
        {running ? "Measuring…" : "Measure scroll trace"}
      </button>
      <output id="baseline-results">{result}</output>
    </details>
  );
}
