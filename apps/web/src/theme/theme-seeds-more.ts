import type { ThemeSeed } from "./theme-derive.ts";
import { T3_SEEDS } from "./theme-seeds-t3.ts";
import { ZERON_SEEDS } from "./theme-seeds-zeron.ts";

export const MORE_SEEDS: readonly ThemeSeed[] = [...T3_SEEDS, ...ZERON_SEEDS];
