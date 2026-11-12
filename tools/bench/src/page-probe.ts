import { createFrameLedger } from "./page-frame-ledger.ts";
import { alignedKeyMs } from "./page-key-paint.ts";
import type { BenchProbe, KeyPaint, LongTask, PaintStamp, ToolEvent } from "./page-probe-types.ts";

export type { BenchProbe, KeyPaint, LongTask, PaintStamp, ToolEvent };

/* runs in the page; must stay self-contained */
export function installProbe(): void {
  const native = PerformanceObserver.supportedEntryTypes.includes("longtask");
  const probe: BenchProbe = {
    longTaskMethod: native ? "longtask" : "raf-gap",
    longTasks: [],
    paintMs: [],
    toolEvents: [],
    maxSeq: 0,
    reset() {
      probe.longTasks.length = 0;
      probe.paintMs.length = 0;
      probe.toolEvents.length = 0;
    },
    paint() {
      return new Promise((resolve) => ledger.add(resolve));
    },
    afterPaint() {
      return probe.paint().then(({ end }) => end);
    },
    keyPaint(start, worked, stamp, doneAt) {
      return { rawMs: stamp.end - start, alignedMs: alignedKeyMs(worked, stamp, doneAt) };
    },
  };
  let received: number[] = [];
  const ledger = createFrameLedger<(stamp: PaintStamp) => void>();
  const frameStarts: number[] = [];
  const paintChannel = new MessageChannel();

  /* rAF, then a task after its paint */
  paintChannel.port1.addEventListener("message", () => {
    const frameStart = frameStarts.shift() ?? 0;
    const end = performance.now();

    ledger.settle().forEach((resolve) => resolve({ frameStart, end }));
  });
  paintChannel.port1.start();

  const tick = (frameStart: number): void => {
    frameStarts.push(frameStart);
    paintChannel.port2.postMessage(null);
    requestAnimationFrame(tick);
  };

  requestAnimationFrame(tick);

  window.markhorBench = probe;

  let lastFrame = 0;

  const frameGap = (now: number): void => {
    if (lastFrame > 0 && now - lastFrame > 50) {
      probe.longTasks.push({ start: lastFrame, duration: now - lastFrame });
    }

    lastFrame = now;
    requestAnimationFrame(frameGap);
  };

  if (native) {
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) {
        probe.longTasks.push({ start: entry.startTime, duration: entry.duration });
      }
    }).observe({ type: "longtask", buffered: true });
  } else {
    requestAnimationFrame(frameGap);
  }

  function noteRecord(record: string, at: number): void {
    const data = record
      .split("\n")
      .filter((line) => line.startsWith("data:"))
      .map((line) => line.slice(5).trimStart())
      .join("\n");

    if (data === "") {
      return;
    }

    try {
      const event: unknown = JSON.parse(data);

      if (typeof event !== "object" || event === null || !("seq" in event)) {
        return;
      }

      probe.maxSeq = Math.max(probe.maxSeq, Number(event.seq));

      const conversation = "conversation_id" in event ? event.conversation_id : null;
      const type = "type" in event ? event.type : null;

      const viewed = new URLSearchParams(window.location.search).get("c");

      if (type === "run.text" && conversation === viewed) {
        received.push(at);
      }

      if ((type === "run.tool_call" || type === "run.tool_result") && conversation === viewed) {
        probe.toolEvents.push({ type, at });
      }
    } catch {
      console.error("bench probe: unparsable SSE data", data.slice(0, 120));
    }
  }

  async function tap(stream: ReadableStream<Uint8Array>): Promise<void> {
    const reader = stream.getReader();
    const decoder = new TextDecoder();
    let buffer = "";

    while (true) {
      const chunk = await reader.read().catch(() => null);

      if (!chunk || chunk.done) {
        return;
      }

      const at = performance.now();

      buffer += decoder.decode(chunk.value, { stream: true }).replaceAll("\r\n", "\n");

      const records = buffer.split("\n\n");

      buffer = records.pop() ?? "";
      records.forEach((record) => noteRecord(record, at));
    }
  }

  const originalFetch = window.fetch.bind(window);

  window.fetch = async (input, init) => {
    const response = await originalFetch(input, init);
    const url = input instanceof Request ? input.url : String(input);

    if (!url.includes("/v1/events") || !response.body) {
      return response;
    }

    const [app, mine] = response.body.tee();

    void tap(mine);

    return new Response(app, {
      status: response.status,
      statusText: response.statusText,
      headers: response.headers,
    });
  };

  function painted(starts: number[]): void {
    void probe.paint().then(({ end }) => {
      starts.forEach((start) => probe.paintMs.push(end - start));
    });
  }

  window.addEventListener("popstate", () => {
    received = [];
  });

  const observer = new MutationObserver((mutations) => {
    const touched = mutations.some((mutation) => {
      const target = mutation.target;
      const element = target instanceof Element ? target : target.parentElement;

      return element !== null && element.closest(".assistant-text") !== null;
    });

    if (received.length === 0 || !touched) {
      return;
    }

    const starts = received;

    received = [];
    painted(starts);
  });

  document.addEventListener("DOMContentLoaded", () => {
    observer.observe(document.body, { subtree: true, childList: true, characterData: true });
  });
}

/* ledger is stringified beside the probe */
export const PROBE_SCRIPT = `const createFrameLedger = ${createFrameLedger.toString()};const alignedKeyMs = ${alignedKeyMs.toString()};(${installProbe.toString()})();`;
