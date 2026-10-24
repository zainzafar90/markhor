import { useEffect, useState, type ReactElement } from "react";

import { latencyStats, resetPaintLatency, type LatencyStats } from "./paint-latency.ts";

function domRows(): number {
  return document.querySelectorAll(".transcript-row").length;
}

function loadedBlocks(): number {
  return Number(document.querySelector(".transcript")?.getAttribute("data-loaded-blocks") ?? 0);
}

/* dev-only readout for ?mock=1&perf=1 */
export function PerfPanel(): ReactElement {
  const [stats, setStats] = useState<LatencyStats>(latencyStats);
  const [rows, setRows] = useState({ dom: 0, loaded: 0 });

  useEffect(() => {
    const timer = window.setInterval(() => {
      setStats(latencyStats());
      setRows({ dom: domRows(), loaded: loadedBlocks() });
    }, 500);

    return () => window.clearInterval(timer);
  }, []);

  return (
    <aside
      className="perf-panel"
      aria-label="Performance probe"
      data-p95={stats.p95.toFixed(1)}
      data-count={stats.count}
    >
      <strong>Stream paint latency</strong>
      <dl>
        <dt>samples</dt>
        <dd>{stats.count}</dd>
        <dt>p50</dt>
        <dd>{stats.p50.toFixed(1)} ms</dd>
        <dt>p95</dt>
        <dd>{stats.p95.toFixed(1)} ms</dd>
        <dt>max</dt>
        <dd>{stats.max.toFixed(1)} ms</dd>
        <dt>block renders</dt>
        <dd>{stats.blockRenders}</dd>
        <dt>loaded blocks</dt>
        <dd>{rows.loaded}</dd>
        <dt>DOM rows</dt>
        <dd>{rows.dom}</dd>
      </dl>
      <button type="button" className="button small" onClick={resetPaintLatency}>
        Reset
      </button>
    </aside>
  );
}
