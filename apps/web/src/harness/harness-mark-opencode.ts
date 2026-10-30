import type { MarkShape } from "./harness-mark-shape.ts";

export const OPENCODE_SHAPE: MarkShape = {
  viewBox: [0, 0, 24, 30],
  parts: [
    { d: "M24 0H0V30H24V0ZM18 6H6V24H18V6Z", evenOdd: true },
    { d: "M18 12H6V24H18V12Z", opacity: 0.45 },
  ],
};
