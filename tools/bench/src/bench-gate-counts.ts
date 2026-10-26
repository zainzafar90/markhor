import { atMost, type Gate } from "./bench-gate-builders.ts";

/* a row judged the same on both engines */
export function plainGate(
  scenario: string,
  name: string,
  target: string,
  measured: string,
  value: number,
  pass: boolean,
): Gate {
  return { scenario, name, target, measured, value, kind: "plain", pass };
}

/* a count that must be zero */
export function zeroGate(scenario: string, name: string, value: number, target = "0"): Gate {
  return plainGate(scenario, name, target, String(value), value, value === 0);
}

/* a count that must equal the target or stay at most it */
export function counted(
  scenario: string,
  name: string,
  target: number,
  value: number,
  kind: "equal" | "atMost",
): Gate {
  const exact = kind === "equal";

  return plainGate(
    scenario,
    name,
    `${exact ? "" : "≤ "}${target}`,
    String(value),
    value,
    exact ? value === target : atMost(value, target),
  );
}
