import type { ThemeSeed } from "../theme-derive.ts";
import { CLASSIC_SEEDS } from "./theme-seeds-classic.ts";
import { EDITOR_SEEDS } from "./theme-seeds-editor.ts";
import { POPULAR_SEEDS } from "./theme-seeds-popular.ts";
import { TERMINAL_SEEDS } from "./theme-seeds-terminal.ts";

export const MORE_SEEDS: readonly ThemeSeed[] = [
  ...CLASSIC_SEEDS,
  ...POPULAR_SEEDS,
  ...EDITOR_SEEDS,
  ...TERMINAL_SEEDS,
];
