import { createContext, type HTMLAttributes, type ReactElement } from "react";

import type { PatchLine } from "./diff-patch.ts";

export type LineBoxInput = {
  path: string;
  lines: readonly PatchLine[];
  anchor: number;
  head: number;
  quote: string;
  draft: string;
  onDraft(text: string): void;
  close(): void;
};

/* PR pane swaps box; null keeps the default */
export type LineExtension = {
  renderBox(input: LineBoxInput): ReactElement;
  marked(path: string, line: PatchLine | undefined): boolean;
  /* a long press on a row calls pick */
  hold(pick: () => void, start: () => void): HTMLAttributes<HTMLDivElement>;
};

export const LineExtensionContext = createContext<LineExtension | null>(null);
