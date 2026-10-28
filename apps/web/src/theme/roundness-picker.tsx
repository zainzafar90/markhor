import type { ReactElement } from "react";

import { Segmented, type SegmentOption } from "../ui/segmented.tsx";
import {
  parseRoundness,
  setRoundness,
  useRoundnessState,
  type Roundness,
} from "./roundness-store.ts";

const OPTIONS: readonly SegmentOption<Roundness>[] = [
  { value: "sharp", label: "Sharp" },
  { value: "soft", label: "Soft" },
  { value: "round", label: "Round" },
];

export function RoundnessPicker(): ReactElement {
  const { value, unsaved } = useRoundnessState();

  return (
    <div className="theme-picker">
      <span className="label">Roundness</span>
      <Segmented
        label="Roundness"
        options={OPTIONS}
        value={value}
        stretch
        onChange={(next) => setRoundness(parseRoundness(next))}
      />
      {unsaved && (
        <p className="form-hint">
          This device would not save the roundness; it lasts until reload.
        </p>
      )}
    </div>
  );
}
