import { HARNESS_LABEL } from "../harness/harness-choice.ts";
import type { FanOutTarget } from "./fan-out-target.ts";

type Labelled = Pick<FanOutTarget, "harness" | "model">;

function baseLabel(target: Labelled): string {
  const name = HARNESS_LABEL[target.harness];

  return target.model === null ? name : `${name} ${target.model}`;
}

/* the server's rule: repeats get #1, #2 in order */
export function targetLabels(targets: readonly Labelled[]): string[] {
  const bases = targets.map(baseLabel);
  const seen = new Map<string, number>();

  return bases.map((base) => {
    if (bases.filter((other) => other === base).length === 1) {
      return base;
    }

    const number = (seen.get(base) ?? 0) + 1;

    seen.set(base, number);

    return `${base} #${number}`;
  });
}
