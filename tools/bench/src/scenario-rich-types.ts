import type { FirstLoad } from "./bench-rich-bundle.ts";
import type { LongTask } from "./page-probe.ts";

export type DrawResult = {
  coldMs: number;
  /* the rest, with the frame warm */
  warmMs: number[];
  failed: number;
  stuck: number;
  /* why each failed diagram failed */
  reasons: string[];
  longTasks: LongTask[];
};

export type FormulaResult = {
  count: number;
  coldMs: number;
  warmMs: number;
  longTasks: LongTask[];
};

export type StreamResult = { rendersBefore: number; rendersAfter: number; seconds: number };

export type ScrollResult = {
  diagrams: number;
  fps: number;
  longTasks: LongTask[];
};

export type NetworkResult = {
  images: number;
  chips: number;
  beforeTap: number;
  /* after one tap on one chip */
  afterTap: number;
};

export type RichResult = {
  bundle: FirstLoad;
  draws: DrawResult;
  formulas: FormulaResult;
  stream: StreamResult;
  scroll: ScrollResult;
  network: NetworkResult;
};
