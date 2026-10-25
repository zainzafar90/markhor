export type LongTask = { start: number; duration: number };

/* a frame's rAF start and the task after its paint */
export type PaintStamp = { frameStart: number; end: number };

/* raw: event stamp to paint; aligned: dispatch, no vsync wait */
export type KeyPaint = { rawMs: number; alignedMs: number };

export type BenchProbe = {
  /* WebKit has no Long Tasks API */
  longTaskMethod: "longtask" | "raf-gap";
  longTasks: LongTask[];
  paintMs: number[];
  maxSeq: number;
  reset(): void;
  paint(): Promise<PaintStamp>;
  /* inside a rAF callback: that frame's paint */
  afterPaint(): Promise<number>;
  keyPaint(start: number, worked: number, stamp: PaintStamp): KeyPaint;
};

declare global {
  interface Window {
    zenroBench?: BenchProbe;
  }
}

/* runs in the page; must stay self-contained */
export function installProbe(): void {
  const native = PerformanceObserver.supportedEntryTypes.includes("longtask");
  const probe: BenchProbe = {
    longTaskMethod: native ? "longtask" : "raf-gap",
    longTasks: [],
    paintMs: [],
    maxSeq: 0,
    reset() {
      probe.longTasks.length = 0;
      probe.paintMs.length = 0;
    },
    paint() {
      return new Promise((resolve) => {
        requestAnimationFrame((frameStart) => {
          void probe.afterPaint().then((end) => resolve({ frameStart, end }));
        });
      });
    },
    afterPaint() {
      return new Promise((resolve) => {
        const channel = new MessageChannel();

        channel.port1.addEventListener(
          "message",
          () => {
            resolve(performance.now());
            channel.port1.close();
          },
          { once: true },
        );
        channel.port1.start();
        channel.port2.postMessage(null);
      });
    },
    keyPaint(start, worked, { frameStart, end }) {
      return { rawMs: end - start, alignedMs: worked + (end - frameStart) };
    },
  };
  let received: number[] = [];

  window.zenroBench = probe;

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
