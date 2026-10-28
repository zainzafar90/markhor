import type { DiagramTheme, FrameReply, FrameRequest } from "./rich-diagram-protocol.ts";

export type DiagramResult =
  | { kind: "drawn"; svg: string; width: number | null }
  /* transient: engine fault, not the diagram */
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

export type FrameJob = {
  id: number;
  source: string;
  theme: DiagramTheme;
  settled: boolean;
  settle(result: DiagramResult): void;
};
