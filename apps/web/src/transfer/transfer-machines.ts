import type { EnvironmentRef } from "../app/app-session.ts";
import { sameMachine, type Machine } from "../contract/transfer/transfer-machine-contract.ts";

/* an environment the hub reaches, so a chat can live there */
export type MoveEnv = { key: string; label: string; machine: Machine };

export const HUB_NEEDED = "Moving needs the hub. See docs/vps-operations.md";

export type MoveChoices =
  | { kind: "ready"; source: MoveEnv; targets: MoveEnv[] }
  | { kind: "unavailable"; reason: string };

function moveEnvOf(ref: EnvironmentRef): MoveEnv | null {
  return ref.machine === undefined
    ? null
    : { key: ref.key, label: ref.label, machine: ref.machine };
}

/* targets are every other environment the hub reaches */
export function moveChoices(refs: readonly EnvironmentRef[], sourceKey: string): MoveChoices {
  const envs = refs.flatMap((ref) => moveEnvOf(ref) ?? []);
  const source = envs.find((env) => env.key === sourceKey);
  const targets = envs.filter((env) => env.key !== sourceKey);

  if (source === undefined || targets.length === 0) {
    return { kind: "unavailable", reason: HUB_NEEDED };
  }

  return { kind: "ready", source, targets };
}

/* the environment a machine names, as the page knows it */
export function envOfMachine(refs: readonly EnvironmentRef[], machine: Machine): MoveEnv | null {
  const found = refs.find((ref) => ref.machine !== undefined && sameMachine(ref.machine, machine));

  return found === undefined ? null : moveEnvOf(found);
}

export function machineLabel(refs: readonly EnvironmentRef[], machine: Machine): string {
  const env = envOfMachine(refs, machine);

  if (env !== null) {
    return env.label;
  }

  return machine.kind === "peer" ? machine.peer_id : "the hub";
}
