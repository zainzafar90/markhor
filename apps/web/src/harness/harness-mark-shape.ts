export type MarkPart = { d: string; opacity?: number; evenOdd?: boolean };

export type MarkShape = {
  viewBox: readonly [number, number, number, number];
  parts: readonly MarkPart[];
};
