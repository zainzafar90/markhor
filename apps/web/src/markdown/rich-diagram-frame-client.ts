import { checkSvg } from "./rich-diagram-guard.ts";
import type { DiagramTheme, FrameReply, FrameRequest } from "./rich-diagram-protocol.ts";

export type DiagramResult =
  | { kind: "drawn"; svg: string; width: number | null }
  /* transient: the engine, not the diagram, is to blame */
  | { kind: "failed"; reason: string; transient: boolean }
  | { kind: "cancelled" };

export type FrameEvents = {
  onReply(reply: FrameReply): void;
  /* the frame died or never loaded */
  onGone(reason: string): void;
};

export type FramePort = { post(request: FrameRequest): void; destroy(): void };

export type FrameClientOptions = {
  open(events: FrameEvents): FramePort;
  /* per drawing, counted from when it is posted */
  timeoutMs: number;
  readyTimeoutMs: number;
  /* an unused frame is dropped after this long */
  idleMs: number;
};

export type Drawing = { result: Promise<DiagramResult>; cancel(): void };

export type FrameClient = { draw(source: string, theme: DiagramTheme): Drawing };

type Job = {
  id: number;
  source: string;
  theme: DiagramTheme;
  settled: boolean;
  settle(result: DiagramResult): void;
};

/* one frame, one drawing at a time; a hang rebuilds only the frame */
export function createFrameClient(options: FrameClientOptions): FrameClient {
  const queue: Job[] = [];
  let port: FramePort | null = null;
  let ready = false;
  let current: Job | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let idleTimer: ReturnType<typeof setTimeout> | null = null;
  let nextId = 1;

  function stopTimer(): void {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  function stopIdle(): void {
    if (idleTimer !== null) {
      clearTimeout(idleTimer);
      idleTimer = null;
    }
  }

  function finish(job: Job, result: DiagramResult): void {
    if (!job.settled) {
      job.settled = true;
      job.settle(result);
    }
  }

  function teardown(): void {
    stopTimer();
    stopIdle();
    port?.destroy();
    port = null;
    ready = false;
  }

  function failAll(reason: string): void {
    const lost = [...(current === null ? [] : [current]), ...queue.splice(0)];

    current = null;
    teardown();
    lost.forEach((job) => finish(job, { kind: "failed", reason, transient: true }));
  }

  function pump(): void {
    if (current !== null) {
      return;
    }

    if (queue.length === 0) {
      stopIdle();
      idleTimer = port === null ? null : setTimeout(teardown, options.idleMs);

      return;
    }

    stopIdle();

    if (port === null) {
      port = options.open({ onReply, onGone });
      timer = setTimeout(() => failAll("the diagram engine did not start"), options.readyTimeoutMs);

      return;
    }

    const next = queue.shift();

    if (!ready || next === undefined) {
      if (next !== undefined) {
        queue.unshift(next);
      }

      return;
    }

    current = next;
    port.post({ type: "render", id: next.id, source: next.source, theme: next.theme });
    timer = setTimeout(() => timedOut(next), options.timeoutMs);
  }

  function timedOut(job: Job): void {
    finish(job, {
      kind: "failed",
      reason: `the drawing took longer than ${options.timeoutMs / 1000} s`,
      transient: false,
    });
    current = null;
    teardown();
    pump();
  }

  function onReply(reply: FrameReply): void {
    if (reply.type === "ready") {
      ready = true;
      stopTimer();
      pump();

      return;
    }

    if (reply.type === "gone") {
      onGone(reply.reason);

      return;
    }

    const job = current;

    if (job === null || job.id !== reply.id) {
      return;
    }

    stopTimer();
    current = null;

    if (reply.type === "failed") {
      finish(job, { kind: "failed", reason: reply.reason, transient: false });
    } else {
      const checked = checkSvg(reply.svg);

      finish(
        job,
        checked.kind === "safe"
          ? { kind: "drawn", svg: reply.svg, width: checked.width }
          : { kind: "failed", reason: checked.reason, transient: false },
      );
    }

    pump();
  }

  function onGone(reason: string): void {
    if (!ready) {
      failAll(`the diagram engine did not start: ${reason}`);

      return;
    }

    const job = current;

    current = null;
    teardown();

    if (job !== null) {
      finish(job, {
        kind: "failed",
        reason: `the diagram frame stopped: ${reason}`,
        transient: true,
      });
    }

    pump();
  }

  return {
    draw(source, theme) {
      const queued: Job = { id: nextId, source, theme, settled: false, settle: () => undefined };
      const result = new Promise<DiagramResult>((resolve) => {
        queued.settle = resolve;
      });

      nextId += 1;
      queue.push(queued);
      pump();

      return {
        result,
        cancel() {
          const at = queue.indexOf(queued);

          if (at !== -1) {
            queue.splice(at, 1);
          }

          finish(queued, { kind: "cancelled" });
        },
      };
    },
  };
}
