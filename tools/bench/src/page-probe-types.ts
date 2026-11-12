export type LongTask = { start: number; duration: number };

export type ToolEvent = { type: string; at: number };

export type PaintStamp = { frameStart: number; end: number };

/* aligned skips the vsync wait */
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
  keyPaint(start: number, worked: number, stamp: PaintStamp, doneAt?: number): KeyPaint;
};

declare global {
  interface Window {
    markhorBench?: BenchProbe;
  }
}
