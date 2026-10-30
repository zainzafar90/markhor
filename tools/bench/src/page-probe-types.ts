export type LongTask = { start: number; duration: number };

/* tool call and result events of the viewed chat, as they arrive */
export type ToolEvent = { type: string; at: number };

/* a frame's rAF start and the task after its paint */
export type PaintStamp = { frameStart: number; end: number };

/* raw: event stamp to paint; aligned: dispatch, no vsync wait */
export type KeyPaint = { rawMs: number; alignedMs: number };

export type BenchProbe = {
  /* WebKit has no Long Tasks API */
  longTaskMethod: "longtask" | "raf-gap";
  longTasks: LongTask[];
  paintMs: number[];
  toolEvents: ToolEvent[];
  maxSeq: number;
  reset(): void;
  paint(): Promise<PaintStamp>;
  /* inside a rAF callback: that frame's paint */
  afterPaint(): Promise<number>;
  keyPaint(start: number, worked: number, stamp: PaintStamp): KeyPaint;
};

declare global {
  interface Window {
    markhorBench?: BenchProbe;
  }
}
