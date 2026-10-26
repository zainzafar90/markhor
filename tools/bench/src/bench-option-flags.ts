import { GROUPS, type Group } from "./bench-groups.ts";

export const LABEL = /^[a-z0-9][a-z0-9-]{0,47}$/;

export function parseGroup(value: string): Group {
  const group = GROUPS.find((name) => name === value);

  if (group === undefined) {
    throw new Error(`unknown group ${JSON.stringify(value)}; use ${GROUPS.join(", ")}`);
  }

  return group;
}
