import { DEFAULT_EFFORT } from "../../contract/agent-controls-contract.ts";
import type { MenuItem } from "../../ui/menu.tsx";
import type { SegmentOption } from "../../ui/segmented.tsx";
import { effortName } from "./model-picker-effort-names.ts";

const EFFORT_PREFIX = "effort:";

/* null: this model has no effort levels, or they have not loaded */
export function effortSegments(items: readonly MenuItem[]): SegmentOption<string>[] | null {
  const levels = items.filter((item) => item.id.startsWith(EFFORT_PREFIX));

  if (levels.length === items.length && levels.length > 1) {
    return levels.map((item) => {
      const value = item.id.slice(EFFORT_PREFIX.length);

      return { value, label: effortName(value, true) };
    });
  }

  return null;
}

/* the trigger names a level only when one is set and the model has levels */
export function effortOnTrigger(items: readonly MenuItem[], current: string): string | null {
  if (current === DEFAULT_EFFORT || effortSegments(items) === null) {
    return null;
  }

  return effortName(current);
}
